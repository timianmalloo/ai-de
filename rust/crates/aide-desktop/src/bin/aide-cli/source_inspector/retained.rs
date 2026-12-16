use super::*;

#[derive(Default)]
pub(super) struct Facts {
    pub(super) definitions: Vec<Definition>,
    exported: BTreeSet<String>,
    imports: Vec<Import>,
    calls: Vec<(Span, String, Language)>,
    shadows: BTreeSet<String>,
    xml: Vec<(Span, String)>,
}

struct Import {
    span: Span,
    module: String,
    symbol: String,
    alias: String,
    language: Language,
}

fn text<'a>(node: Node<'_>, bytes: &'a [u8]) -> Option<&'a str> {
    (node.end_byte() - node.start_byte() <= MAX_NAME)
        .then(|| node.utf8_text(bytes).ok())
        .flatten()
}

pub(super) fn fact(
    facts: &mut Facts,
    file: usize,
    node: Node<'_>,
    bytes: &[u8],
    language: Language,
) -> bool {
    let python = matches!(language, Language::Python);
    let top = !ancestors(node).any(|n| {
        matches!(
            n.kind(),
            "function_definition"
                | "function_declaration"
                | "class_definition"
                | "class_declaration"
                | "method_definition"
                | "if_statement"
                | "try_statement"
        )
    });
    match node.kind() {
        "import_statement" if python && top => {
            let mut cursor = node.walk();
            for child in node.children_by_field_name("name", &mut cursor) {
                let (module, alias) = if child.kind() == "aliased_import" {
                    (
                        child
                            .child_by_field_name("name")
                            .and_then(|n| text(n, bytes)),
                        field_name(child, "alias", bytes),
                    )
                } else {
                    (text(child, bytes), text(child, bytes))
                };
                if let Some((module, alias)) = module.zip(alias) {
                    if !alias.contains('.') {
                        facts.imports.push(Import {
                            span: Span::of(file, child),
                            module: module.into(),
                            symbol: String::new(),
                            alias: alias.into(),
                            language,
                        });
                    }
                }
            }
            return true;
        }
        "function_definition"
        | "function_declaration"
        | "class_definition"
        | "class_declaration"
            if top =>
        {
            if let Some(symbol) = field_name(node, "name", bytes) {
                // Decorators can replace a Python binding. Only plain declarations are navigable.
                if node
                    .parent()
                    .is_some_and(|p| p.kind() == "decorated_definition")
                {
                    return false;
                }
                facts.definitions.push(Definition {
                    span: Span::of(file, node),
                    symbol: symbol.into(),
                    arity: None,
                    is_static: false,
                });
                if python
                    || node.parent().is_some_and(|p| {
                        p.kind() == "export_statement"
                            && !p
                                .utf8_text(bytes)
                                .unwrap_or("")
                                .starts_with("export default")
                    })
                {
                    facts.exported.insert(symbol.into());
                }
                return true;
            }
        }
        "import_from_statement" if python && top => {
            if let Some(module) = node
                .child_by_field_name("module_name")
                .and_then(|n| text(n, bytes))
            {
                let mut cursor = node.walk();
                for child in node.children_by_field_name("name", &mut cursor) {
                    let (symbol, alias) = if child.kind() == "aliased_import" {
                        (
                            child
                                .child_by_field_name("name")
                                .and_then(|n| text(n, bytes)),
                            field_name(child, "alias", bytes),
                        )
                    } else {
                        (text(child, bytes), text(child, bytes))
                    };
                    if let Some((symbol, alias)) = symbol.zip(alias) {
                        facts.imports.push(Import {
                            span: Span::of(file, child),
                            module: module.into(),
                            symbol: symbol.into(),
                            alias: alias.into(),
                            language,
                        });
                    }
                }
                return true;
            }
        }
        "import_statement" if !python && top => {
            let module = node
                .child_by_field_name("source")
                .and_then(|n| text(n, bytes))
                .map(|s| s.trim_matches(['\'', '"']));
            if let Some(module) = module {
                let mut pending = vec![node];
                while let Some(child) = pending.pop() {
                    if child.kind() == "namespace_import" {
                        let mut cursor = child.walk();
                        if let Some(alias) = child
                            .named_children(&mut cursor)
                            .find_map(|n| name(n, bytes))
                        {
                            facts.imports.push(Import {
                                span: Span::of(file, child),
                                module: module.into(),
                                symbol: String::new(),
                                alias: alias.into(),
                                language,
                            });
                        }
                    }
                    if child.kind() == "import_specifier" {
                        if let Some(symbol) = field_name(child, "name", bytes) {
                            let alias = field_name(child, "alias", bytes).unwrap_or(symbol);
                            facts.imports.push(Import {
                                span: Span::of(file, child),
                                module: module.into(),
                                symbol: symbol.into(),
                                alias: alias.into(),
                                language,
                            });
                        }
                    }
                    let mut cursor = child.walk();
                    pending.extend(child.named_children(&mut cursor));
                }
                return true;
            }
        }
        "call" | "call_expression" => {
            if let Some(symbol) = node
                .child_by_field_name("function")
                .and_then(|n| reference(n, bytes))
            {
                facts
                    .calls
                    .push((Span::of(file, node), symbol.into(), language));
            }
            return true;
        }
        "identifier" => {
            // A binding or mutation anywhere poisons the file-wide candidate. This is
            // intentionally conservative rather than pretending to implement runtime scope.
            if node.parent().is_some_and(|p| {
                matches!(
                    p.kind(),
                    "assignment"
                        | "augmented_assignment"
                        | "variable_declarator"
                        | "parameters"
                        | "required_parameter"
                        | "optional_parameter"
                        | "formal_parameters"
                )
            }) {
                if let Some(symbol) = name(node, bytes) {
                    facts.shadows.insert(symbol.into());
                }
                return true;
            }
        }
        _ => {}
    }
    false
}

fn reference(node: Node<'_>, bytes: &[u8]) -> Option<String> {
    if let Some(name) = name(node, bytes) {
        return Some(name.into());
    }
    let (left, right) = match node.kind() {
        "attribute" => ("object", "attribute"),
        "member_expression" => ("object", "property"),
        _ => return None,
    };
    Some(format!(
        "{}.{}",
        field_name(node, left, bytes)?,
        node.child_by_field_name(right)
            .and_then(|n| text(n, bytes))?
    ))
}

fn candidates(input: &Inputs, caller: usize, import: &Import) -> Vec<usize> {
    let path = &input.files[caller].path;
    let mut base = path.parent().unwrap_or(Path::new("")).to_path_buf();
    let mut paths = Vec::new();
    if matches!(import.language, Language::Python) {
        let dots = import.module.bytes().take_while(|b| *b == b'.').count();
        if dots == 0 {
            base = PathBuf::new();
        }
        for _ in 1..dots {
            if !base.pop() {
                return Vec::new();
            }
        }
        for part in import.module[dots..].split('.').filter(|s| !s.is_empty()) {
            base.push(part);
        }
        paths.push(base.with_extension("py"));
        paths.push(base.join("__init__.py"));
    } else {
        if !import.module.starts_with("./") && !import.module.starts_with("../") {
            return Vec::new();
        }
        for part in Path::new(&import.module).components() {
            match part {
                Component::Normal(p) => base.push(p),
                Component::CurDir => {}
                Component::ParentDir => {
                    if !base.pop() {
                        return Vec::new();
                    }
                }
                _ => return Vec::new(),
            }
        }
        if base.extension().is_some() {
            paths.push(base);
        } else {
            for ext in ["ts", "tsx"] {
                paths.push(base.with_extension(ext));
                paths.push(base.join(format!("index.{ext}")));
            }
        }
    }
    input
        .files
        .iter()
        .enumerate()
        .filter_map(|(i, f)| paths.contains(&f.path).then_some(i))
        .collect()
}

fn unique<'a>(mut values: impl Iterator<Item = &'a Definition>) -> Option<&'a Definition> {
    let first = values.next()?;
    values.next().is_none().then_some(first)
}

pub(super) fn resolve(
    inputs: &Inputs,
    indexed: &BTreeMap<usize, super::Facts>,
    edges: &mut Vec<Edge>,
    unbound: &mut usize,
) {
    for (file, facts) in indexed {
        let facts = &facts.retained;
        let mut aliases = BTreeMap::new();
        for import in &facts.imports {
            let files = candidates(inputs, *file, import);
            let target = if files.len() == 1 {
                indexed.get(&files[0]).and_then(|f| {
                    unique(f.retained.definitions.iter().filter(|d| {
                        d.symbol == import.symbol
                            && f.retained.exported.contains(&d.symbol)
                            && !f.retained.shadows.contains(&d.symbol)
                    }))
                })
            } else {
                None
            };
            insert_unique(&mut aliases, import.alias.as_str(), target);
            if let Some(target) = target {
                let mut relationship = edge(import.language, import.span, &import.symbol, target);
                relationship.relation = "imports";
                edges.push(relationship);
            } else if import.symbol.is_empty()
                && files.len() == 1
                && indexed.contains_key(&files[0])
            {
                let bytes = &inputs.files[files[0]].bytes;
                let target = Definition {
                    span: Span {
                        file: files[0],
                        start: 0,
                        end: bytes.len(),
                        first_line: 1,
                        last_line: bytes.iter().filter(|b| **b == b'\n').count()
                            + usize::from(!bytes.ends_with(b"\n")),
                    },
                    symbol: import.module.clone(),
                    arity: None,
                    is_static: false,
                };
                let mut relationship = edge(import.language, import.span, &import.module, &target);
                relationship.relation = "imports";
                edges.push(relationship);
            } else {
                *unbound += 1;
            }
        }
        for (span, symbol, language) in &facts.calls {
            let target = if facts
                .shadows
                .contains(symbol.split('.').next().unwrap_or(symbol))
            {
                None
            } else if let Some((alias, member)) = symbol.split_once('.') {
                let mut imports = facts.imports.iter().filter(|i| i.alias == alias);
                imports
                    .next()
                    .filter(|i| i.symbol.is_empty() && imports.next().is_none())
                    .and_then(|i| {
                        let files = candidates(inputs, *file, i);
                        if files.len() != 1 {
                            return None;
                        }
                        indexed.get(&files[0]).and_then(|f| {
                            unique(f.retained.definitions.iter().filter(|d| {
                                d.symbol == member
                                    && f.retained.exported.contains(member)
                                    && !f.retained.shadows.contains(member)
                            }))
                        })
                    })
            } else if let Some(candidate) = aliases.get(symbol.as_str()) {
                candidate.flatten()
            } else {
                unique(facts.definitions.iter().filter(|d| d.symbol == *symbol))
            };
            if let Some(target) = target {
                edges.push(edge(*language, *span, symbol, target));
            } else {
                *unbound += 1;
            }
        }
        for (span, symbol) in &facts.xml {
            let target = unique(
                indexed
                    .values()
                    .flat_map(|f| {
                        f.cs_methods
                            .iter()
                            .map(|(_, d)| d)
                            .chain(f.retained.definitions.iter())
                    })
                    .filter(|d| d.symbol == *symbol),
            );
            if let Some(target) = target {
                let mut relationship = edge(Language::Xaml, *span, symbol, target);
                relationship.relation = "references";
                edges.push(relationship);
            } else {
                *unbound += 1;
            }
        }
    }
}

pub(super) fn xml(
    file: usize,
    bytes: &[u8],
    deadline: Instant,
    syntax_left: &mut usize,
    limit: usize,
) -> Result<(super::Facts, usize), &'static str> {
    use quick_xml::{events::Event, Reader};
    let mut reader = Reader::from_reader(bytes);
    let mut facts = super::Facts::default();
    let mut owner = None;
    let mut count = 0;
    let mut depth = 0usize;
    let mut line = 1;
    let mut x_namespace = false;
    let mut roots = 0;
    loop {
        if Instant::now() >= deadline {
            return Err("parse-time-limit");
        }
        if *syntax_left == 0 || count >= MAX_FILE_NODES {
            return Err("syntax-limit");
        }
        *syntax_left -= 1;
        let start = reader.buffer_position() as usize;
        let event = reader.read_event().map_err(|_| "syntax-error")?;
        let end = reader.buffer_position() as usize;
        let first_line = line;
        line += bytes[start..end].iter().filter(|b| **b == b'\n').count();
        let span = Span {
            file,
            start,
            end,
            first_line,
            last_line: line,
        };
        match event {
            Event::Start(ref element) | Event::Empty(ref element) => {
                let root = depth == 0;
                if root {
                    roots += 1;
                    if roots != 1 {
                        return Err("syntax-error");
                    }
                }
                if matches!(event, Event::Start(_)) {
                    depth += 1;
                }
                if depth > MAX_SYNTAX_DEPTH {
                    return Err("syntax-limit");
                }
                let mut attributes = Vec::new();
                for attr in element.attributes() {
                    let attr = attr.map_err(|_| "syntax-error")?;
                    let value = attr
                        .normalized_value(quick_xml::XmlVersion::Implicit1_0)
                        .map_err(|_| "syntax-error")?
                        .into_owned();
                    if value.len() > MAX_NAME {
                        return Err("index-limit");
                    }
                    attributes.push((attr.key.as_ref().as_bytes().to_vec(), value));
                }
                for (key, value) in &attributes {
                    if key == b"xmlns:x" {
                        if count != 0 && depth > 1 {
                            return Err("unsupported-xml-namespace-rebinding");
                        }
                        x_namespace = value == "http://schemas.microsoft.com/winfx/2006/xaml";
                    }
                }
                for (key, value) in &attributes {
                    if key == b"x:Class" && x_namespace && owner.is_none() && root {
                        owner = Some(value.clone());
                        facts.retained.xml.push((span, value.clone()));
                    }
                }
                for (key, value) in attributes {
                    // Retained event-handler connections only. Binding paths, commands,
                    // resources and framework types require semantics we do not have.
                    if matches!(
                        key.as_slice(),
                        b"Click" | b"Loaded" | b"Unloaded" | b"SelectionChanged" | b"TextChanged"
                    ) && !value.contains(['{', '}'])
                    {
                        if let Some(owner) = &owner {
                            facts.retained.xml.push((span, format!("{owner}.{value}")));
                        }
                    }
                }
            }
            Event::End(_) => {
                depth = depth.checked_sub(1).ok_or("syntax-error")?;
            }
            Event::DocType(_) => return Err("unsupported-xml-doctype"),
            Event::Eof => {
                if depth != 0 {
                    return Err("syntax-error");
                }
                break;
            }
            _ => {}
        }
        count += 1;
        if count > limit {
            return Err("index-limit");
        }
    }
    Ok((facts, count))
}
