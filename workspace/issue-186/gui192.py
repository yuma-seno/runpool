def sub(p,o,n,c=1):
    s=open(p).read(); assert s.count(o)>=1,(p,o); open(p,'w').write(s.replace(o,n,c))

i='src/isolation.rs'
sub(i,'''            "the Podman engine is rootful. Make it rootless (on Windows and macOS: \\
             `podman machine set --rootful=false`; on Linux: run runpool as an ordinary user)"''','''            "the Podman engine is rootful. Use a rootless one (`runpool config set engine \\
             podman`, and make Podman rootless: on Windows and macOS `podman machine set \\
             --rootful=false`; on Linux run runpool as an ordinary user)"''')
sub(i,'''            "Podman did not answer whether it is rootless. Start it (on Windows and macOS: \\
             `podman machine start`), then reload or restart runpool"''','''            "Podman did not answer whether it is rootless. Start it (on Windows and macOS: \\
             `podman machine start`; `runpool config set engine podman` if it is not the \\
             configured engine), then restart runpool"''')
sub(i,'''         `config set` does not edit the old [github] layout: there, write these keys under \\
         [container].",''','''         Restart runpool after changing the file. `config set` does not edit the old [github] \\
         layout: there, write these keys under [container].",''')

g='src/gui/settings.rs'
sub(g,'''            ui.label("Labels");
            ui.add(
                egui::TextEdit::singleline(&mut f.labels).hint_text("ubuntu-latest, self-hosted"),
            );
            ui.end_row();
''','''            ui.label("Labels");
            ui.add(
                egui::TextEdit::singleline(&mut f.labels).hint_text("ubuntu-latest, self-hosted"),
            );
            ui.end_row();
            isolation_rows(ui, f);
''')
sub(g,'''                            ui.label("Labels");
                            ui.text_edit_singleline(&mut form.labels);
                            ui.end_row();
''','''                            ui.label("Labels");
                            ui.text_edit_singleline(&mut form.labels);
                            ui.end_row();
                            isolation_rows(ui, form);
''')
sub(g,'''                        ui.label(row.labels.join(", "));
                        ui.end_row();
''','''                        ui.label(row.labels.join(", "));
                        ui.end_row();
                        ui.label("Isolation");
                        ui.label(if row.custom { "custom" } else { "strict" });
                        ui.end_row();
                        ui.label("Containers in jobs");
                        ui.label(if row.nested_containers { "yes" } else { "no" });
                        ui.end_row();
''')
sub(g,'''/// Overwrite before dropping''','''fn isolation_rows(ui: &mut egui::Ui, f: &mut AddForm) {
    ui.label("Isolation");
    ui.checkbox(
        &mut f.custom,
        "custom (allows extra_args, Docker and rootful engines)",
    );
    ui.end_row();
    ui.label("Containers in jobs");
    ui.checkbox(&mut f.nested_containers, "private repositories only");
    ui.end_row();
}

/// Overwrite before dropping''')

c='src/config.rs'
sub(c,'extra_args = []\n','''extra_args = []
# "strict" (the default) accepts only a rootless Podman and no extra_args. "custom" lifts
# both limits.
# isolation = "strict"
# Lets jobs run containers inside the runner (see README, "Containers inside jobs").
# With extra_args, a rootful engine or this, the repository has to be private.
# nested_containers = false
''')

e='examples/runpool.toml'
sub(e,'''# For containers inside jobs (rootless Podman), set `engine = "podman"` above and uncomment this.
# See README, "Containers inside jobs".
# extra_args = ["--security-opt", "label=disable", "--device", "/dev/fuse"]''','''# For containers inside jobs (rootless Podman, private repositories only), uncomment this.
# See README, "Containers inside jobs".
# nested_containers = true''')

d='examples/Dockerfile'
sub(d,'''# Rootless podman for jobs (`docker` is a link to it). Run the container with
# `--security-opt label=disable --device /dev/fuse`; without them jobs that use no containers still work.''','''# Rootless podman for jobs (`docker` is a link to it). Set `nested_containers = true` for the
# repository; without it jobs that use no containers still work.''')

r='README.md'
sub(r,'''The engine outside must be rootless Podman too. Neither''','''The engine outside must be rootless Podman too, and the repository must be private: runpool checks this before it registers a runner. Neither''')
sub(r,'''extra_args = ["--security-opt", "label=disable", "--device", "/dev/fuse"]
```

`label=disable` turns''','''nested_containers = true
```

`nested_containers` starts the runner with `--security-opt label=disable --device /dev/fuse`. `label=disable` turns''')
sub(r,'Limit the runner itself through `extra_args`.','Limiting the runner itself through `extra_args` needs `isolation = "custom"`.')
sub(r,'''   extra_args = ["--security-opt", "label=disable", "--device", "/dev/fuse"]
   # no''','''   nested_containers = true
   # no''')
sub(r,''' --extra-arg=--security-opt --extra-arg=label=disable --extra-arg=--device --extra-arg=/dev/fuse''',''' --nested-containers''')
sub(r,'''   `--extra-arg` replaces the current list, so repeat any argument you already had. Add''','''   `extra_args` that only passed those two options can be emptied (`runpool config set repo.OWNER/REPO.extra_args []`). Add''')
sub(r,'To go back, run the same steps with `engine` set to `docker`.','To go back, set `isolation = "custom"` for each repository (Docker is refused otherwise) and run the same steps with `engine` set to `docker`.')
