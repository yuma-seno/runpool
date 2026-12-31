def sub(f,a,b):
    s=open(f).read(); assert s.count(a)==1,(f,a,s.count(a)); open(f,'w').write(s.replace(a,b))
f='tests/fake-engine.sh'
sub(f,'''# The engine has 8 CPUs, 16 GiB of memory and 90 GiB free (`disk-full`: 1 GiB). `no-memory`,''','''# The engine has 8 CPUs, 16 GiB of memory and 90 GiB free; with `disk-full` only 1 GiB of that
# can be written without root, which `info` does not tell. `stop-fails` fails the first stop. `no-memory`,''')
sub(f,'''  used=10737418240
  [ ! -e "$d/disk-full" ] || used=106300440576
  echo "8 17179869184 107374182400 $used"
''','''  echo "8 17179869184 107374182400 10737418240"
''')
sub(f,'''  echo "cpu.max $quota 100000"
''','''  echo "cpu.max $quota 100000"
  avail=94371840
  [ ! -e "$d/disk-full" ] || avail=1048576
  echo "disk.avail $avail"
''')
sub(f,'''stop*) : >"$d/stopped" ;;''','''stop*)
  if [ -e "$d/stop-fails" ]; then
    rm "$d/stop-fails"
    exit 125
  fi
  : >"$d/stopped"
  ;;''')
f='src/pool.rs'
sub(f,'''        assert!(job.asked.is_empty(), "{:?}", job.asked);
    }

    /// The stand-in's `slow`''','''        assert!(job.asked.is_empty(), "{:?}", job.asked);
        let probe = job.at("probe", |c| c.contains("memory.max"));
        assert!(job.helper_is_removed_after(probe), "{:#?}", job.calls);
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn a_stop_that_fails_is_tried_again() {
        let job = OneJob::run("disk_gb = 30\\n", false, Some("big-disk stop-fails")).await;
        let stops = job.calls.iter().filter(|c| c.starts_with("stop ")).count();
        assert_eq!(stops, 2, "{:#?}", job.calls);
    }

    /// The stand-in's `slow`''')
sub(f,'''            if let Some(m) = marker {''','''            for m in marker.iter().flat_map(|m| m.split(' ')) {''')
