//! Discover models only when the operator requests local comparison.
use crate::comparison::Comparison;
use aide_core::privacy::{contains_sensitive, contains_sensitive_arguments};
use serde::Deserialize;
use std::{
    env, fs,
    io::{self, Write},
    path::{Path, PathBuf},
    process::{Command, Stdio},
};

#[derive(Deserialize)]
struct Catalog {
    version: String,
    models: Vec<Model>,
}

#[derive(Deserialize)]
struct Model {
    name: String,
    digest: String,
}

fn validate_route(route: &str) -> io::Result<()> {
    if route.is_empty()
        || route.len() > 48
        || !route
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"_-".contains(&b))
    {
        return Err(io::Error::other("Use a simple route name."));
    }
    Ok(())
}

fn validate_name(name: &str) -> io::Result<()> {
    let valid_part = |part: &str| {
        !part.is_empty()
            && part
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b"_.-".contains(&b))
    };
    let (path, tag) = name
        .split_once(':')
        .map_or((name, None), |(path, tag)| (path, Some(tag)));
    if name.len() > 128
        || path.split('/').count() > 3
        || !path.split('/').all(valid_part)
        || !tag.is_none_or(valid_part)
        || contains_sensitive(name.as_bytes())
    {
        return Err(io::Error::other("Invalid model name."));
    }
    Ok(())
}

fn resolve<'a>(models: &'a [Model], name: &str) -> io::Result<&'a Model> {
    let mut matches = models.iter().filter(|model| model.name == name);
    let model = matches.next().ok_or_else(|| {
        io::Error::other("Model not installed. Run compare local to list available models.")
    })?;
    if matches.next().is_some() {
        return Err(io::Error::other("Model identity is missing or ambiguous."));
    }
    Ok(model)
}

fn direct_binding(exe: &Path, route: &str, model: &Model) -> io::Result<String> {
    let name = model.name.as_str();
    let path = exe
        .to_str()
        .filter(|s| !s.contains('"'))
        .ok_or_else(|| io::Error::other("Unsupported adapter path."))?;
    let command = format!("bind {route} {name} \"{path}\" run {name} {}", model.digest);
    // Do not permit quoting or escaping to change the selected recipient.
    if crate::command_line::parse(&command).ok().as_deref()
        != Some(&[
            "bind".to_owned(),
            route.to_owned(),
            name.to_owned(),
            path.to_owned(),
            "run".to_owned(),
            name.to_owned(),
            model.digest.clone(),
        ])
    {
        return Err(io::Error::other(
            "Cannot represent the exact route arguments.",
        ));
    }
    Ok(command)
}

fn adapter(exe: &Path) -> Command {
    let mut command = Command::new(exe);
    command.env_clear().stdin(Stdio::null());
    if let Some(system) = env::var_os("SystemRoot") {
        command.env("SystemRoot", system);
    }
    command
}

fn discover() -> io::Result<(PathBuf, Catalog)> {
    let exe = env::current_exe()
        .map_err(|_| io::Error::other("Cannot locate the local model adapter."))?
        .with_file_name(format!("aide-ollama{}", env::consts::EXE_SUFFIX));
    let missing =
        || io::Error::other("Install the local adapter beside the CLI or build --bin aide-ollama.");
    if !fs::symlink_metadata(&exe).map_err(|_| missing())?.is_file() {
        return Err(missing());
    }
    let unavailable =
        || io::Error::other("Cannot list local models. Check the local Ollama service.");
    let mut child = adapter(&exe)
        .arg("list")
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|_| unavailable())?;
    let output = crate::runtime::protected_capture(child.stdout.take().expect("piped stdout"));
    if !child.wait().map_err(|_| unavailable())?.success() {
        return Err(unavailable());
    }
    Ok((exe, parse_catalog(&output)?))
}

fn parse_catalog(output: &str) -> io::Result<Catalog> {
    let invalid = || io::Error::other("Invalid local model catalog.");
    let catalog: Catalog = serde_json::from_str(output).map_err(|_| invalid())?;
    if catalog.version.is_empty()
        || catalog.version.len() > 128
        || catalog.version.chars().any(char::is_control)
        || contains_sensitive(catalog.version.as_bytes())
        || catalog.models.iter().any(|model| {
            validate_name(&model.name).is_err()
                || model.digest.len() != 64
                || !model.digest.bytes().all(|b| b.is_ascii_hexdigit())
        })
    {
        return Err(invalid());
    }
    Ok(catalog)
}

pub fn warm(name: &str) -> io::Result<Command> {
    validate_name(name)?;
    let (exe, catalog) = discover()?;
    let model = resolve(&catalog.models, name)?;
    let mut command = adapter(&exe);
    command.args(["warm", &model.name, &model.digest]);
    Ok(command)
}

pub fn handle(comparison: &mut Comparison, args: &str, out: &mut dyn Write) -> io::Result<()> {
    let fields: Vec<_> = args.split_whitespace().collect();
    if !matches!(fields.len(), 0 | 2) {
        return Err(io::Error::other("Usage: compare local [NAME MODEL]"));
    }
    if let [route, name] = fields.as_slice() {
        if contains_sensitive_arguments(&fields) {
            comparison.invalidate_sensitive_binding(route);
            return Err(io::Error::other(
                "Credentials cannot be local model arguments.",
            ));
        }
        validate_route(route)?;
        validate_name(name)?;
        let (exe, catalog) = discover()?;
        let model = resolve(&catalog.models, name)?;
        return comparison.handle(&direct_binding(&exe, route, model)?, out);
    }
    let (_, catalog) = discover()?;
    writeln!(
        out,
        "Ollama {} · {} local models",
        catalog.version,
        catalog.models.len()
    )?;
    for model in catalog.models {
        writeln!(out, "{}  {}", model.name, model.digest)?;
    }
    writeln!(
        out,
        "Cold start: compare warm MODEL, then status. Bind each with compare local NAME MODEL. No prompt sent."
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn malformed_catalogs_have_a_fixed_diagnostic() {
        for output in [
            r#"{"version":"0.0-test","models":"demo1234"}"#,
            r#"{"version":"demo1234","models":[{"name":"fixture:1","digest":"demo1234"}]}"#,
        ] {
            assert_eq!(
                parse_catalog(output).err().unwrap().to_string(),
                "Invalid local model catalog."
            );
        }
    }

    #[test]
    fn only_exact_unambiguous_bindings_cross_the_command_boundary() {
        let path = Path::new(r"C:\Program Files\AI-DE\aide-ollama.exe");
        let models = [Model {
            name: "alpha:3b".into(),
            digest: "a".repeat(64),
        }];
        let command = direct_binding(path, "one", resolve(&models, "alpha:3b").unwrap()).unwrap();
        assert_eq!(
            crate::command_line::parse(&command).unwrap()[3],
            path.to_str().unwrap()
        );
        assert!(resolve(&models, "absent").is_err());
        assert!(validate_route("one run").is_err());
        let duplicate = [
            models,
            [Model {
                name: "alpha:3b".into(),
                digest: "b".repeat(64),
            }],
        ]
        .into_iter()
        .flatten()
        .collect::<Vec<_>>();
        assert!(resolve(&duplicate, "alpha:3b").is_err());
    }
}
