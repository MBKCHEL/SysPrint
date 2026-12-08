# Disable file completions by default for sysprint
complete -c sysprint -f

# Flags expecting a file path
complete -c sysprint -l config -r -F -d 'Path to configuration file'
complete -c sysprint -l custom-logo-path -r -F -d 'Path to custom logo file'

# Flags expecting a value
complete -c sysprint -l logo -r -d 'Select logo'
complete -c sysprint -l logo-color -r -d 'Set logo color'

# Switches / boolean flags
complete -c sysprint -l generate-config -d 'Generate default configuration file'
complete -c sysprint -l hide-system -d 'Hide system section'
complete -c sysprint -l hide-cpu -d 'Hide CPU section'
complete -c sysprint -l hide-gpu -d 'Hide GPU section'
complete -c sysprint -l hide-memory -d 'Hide memory section'
complete -c sysprint -l hide-other -d 'Hide other section'
complete -c sysprint -l hide-disks -d 'Hide disks section'
complete -c sysprint -l fast-mode -d 'Enable fast mode'
complete -c sysprint -l compact-mode -d 'Enable compact mode'
complete -c sysprint -l show-sysprint-start-time -d 'Show execution time'
complete -c sysprint -l alloc-report -d 'Show allocation report'
complete -c sysprint -s v -l version -d 'Print version information'
complete -c sysprint -s h -l help -d 'Print help information'
