import Router from "https://deno.land/x/routets@v5.0.0/Router.ts"

Deno.serve({ port: 8080 }, new Router({ root: "routes" }))

await fetch("http://localhost:8080/")
	.then(response => response.text())
	.then(console.log)

Deno.exit(0)