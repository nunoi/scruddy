# scruddy
Script Buddy - Script linking tool

## Description
This is a tool with text interactive interface. Its purpose is to 
aid you linking scripts from a "bin" directory which holds 
the links to scripts which you want to have available in your path.

It presents you with a list of executable files from your "scripts" directory,
shows which ones are already linked and allows you to automatically create
a link to unlinked scripts.

## Configuration

Configuration file: `$XDG_CONFIG_HOME/.config/scruddy/scruddy.toml`

Available themes can be found [here](https://github.com/ricardodantas/ratatui-themes)

### Sample configuration file

~~~toml
# theme name
theme = "CatppuccinMocha"
# directory where links are located
dlinks = "/home/user/bin/"
# directory where scripts are located (subdirs are used by scruddy)
dscripts = "/home/user/src/bash-scripts/src"
# maximum depth to read scripts dir
max_depth = "2"
# ignore list - gitignore format
ignore = [ "class/**",
           "legacy/**",
           "samba/**"
]
~~~

## Important caveats

* Directories are ignored
* Non-executable files are ignored
* Although intended for text scripts, it will work just as well with binaries
* Subdirectories are processed (up until `max_depth` option)
* The link created will have the same name as the script file which it will 
link to
* Errors will be triggered in the following situations
    + Wrong or not enough permissions
    + A file (or link) with the same name already exists in links directory
    + If there are files with same name in distinct subdirectories, only one
    them is allowed to be linked since the links directory has no subdirectories
* If a script is linked to by a link with a different name it will be
ignored and the user can create another link to same script

## License

This project is licensed under the MIT License - see the [LICENSE](LICENSE) file 
