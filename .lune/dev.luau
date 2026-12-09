local cli = require "@link/Cli"
local tether = require "@link/Tether"

cli.main(function(args: cli.ParsedArgs): ()
    tether.serve(args.flags.open == true)
end)
