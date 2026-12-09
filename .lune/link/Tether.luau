local cli = require "./Cli"

local tether = {}

function tether.serve(open: boolean): ()
    local args: { string } = { "serve", "--auth", "files", "--sourcemap", "sourcemap.json", "--include-non-scripts" }
    if open then
        table.insert(args, "--open")
    end

    cli.run("tether", args, { forward = true, check = false })
end

function tether.sourcemap(output: string, project: string?): ()
    local args: { string } = { "sourcemap", "--include-non-scripts", "--output", output }
    if project then
        table.insert(args, "--project")
        table.insert(args, project)
    end

    cli.run("tether", args)
end

return tether
