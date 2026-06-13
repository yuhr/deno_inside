console.log("Hello, from Deno Inside!")
console.log(await(await fetch("https://example.com")).text())