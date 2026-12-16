//! Discover models only when the operator requests local comparison.
use crate::comparison::Comparison;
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

fn binding(exe: &Path, route: &str, name: &str, models: &[Model]) -> io::Result<String> {
    if route.is_empty()
        || !route
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"_-".contains(&b))
    {
        return Err(io::Error::other("Use a simple route name."));
    }
    let model = resolve(models, name)?;
    direct_binding(exe, route, model)
}

fn resolve<'a>(models: &'a [Model], name: &str) -> io::Result<&'a Model> {
    if name.is_empty()
        || !name
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"_.-/:".contains(&b))
    {
        return Err(io::Error::other("Invalid model name."));
    }
    let mut matches = models.iter().filter(|model| model.name == name);
    let model = matches.next().ok_or_else(|| {
        io::Error::other("Model not installed. Run compare local to list available models.")
    })?;
    if matches.next().is_some()
        || model.digest.len() != 64
        || !model.digest.bytes().all(|b| b.is_ascii_hexdigit())
    {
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
    let exe = env::current_exe()?.with_file_name(format!("aide-ollama{}", env::consts::EXE_SUFFIX));
    let missing =
        || io::Error::other("Install the local adapter beside the CLI or build --bin aide-ollama.");
    if !fs::symlink_metadata(&exe).map_err(|_| missing())?.is_file() {
        return Err(missing());
    }
    let result = adapter(&exe).arg("list").output()?;
    if !result.status.success() {
        return Err(io::Error::other(format!(
            "Cannot list local models. Check Ollama. {}",
            String::from_utf8_lossy(&result.stderr).trim()
        )));
    }
    let catalog: Catalog = serde_json::from_slice(&result.stdout)?;
    Ok((exe, catalog))
}

pub fn warm(name: &str) -> io::Result<Command> {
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
    let (exe, catalog) = discover()?;
    if let [route, name] = fields.as_slice() {
        return comparison.handle(&binding(&exe, route, name, &catalog.models)?, out);
    }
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
    fn only_exact_unambiguous_bindings_cross_the_command_boundary() {
        let path = Path::new(r"C:\Program Files\AI-DE\aide-ollama.exe");
        let models = [Model {
            name: "alpha:3b".into(),
            digest: "a".repeat(64),
        }];
        let command = binding(path, "one", "alpha:3b", &models).unwrap();
        assert_eq!(
            crate::command_line::parse(&command).unwrap()[3],
            path.to_str().unwrap()
        );
        assert!(binding(path, "one", "absent", &models).is_err());
        assert!(binding(path, "one run", "alpha:3b", &models).is_err());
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
        assert!(binding(path, "one", "alpha:3b", &duplicate).is_err());
    }
}
