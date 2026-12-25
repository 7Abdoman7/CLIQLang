// Prints the arguments it was given as one line of ASCII JSON, for shells.test.js.
console.log(JSON.stringify(process.argv.slice(2)).replace(/[^ -~]/g, (c) => `\\u${c.charCodeAt(0).toString(16).padStart(4, '0')}`));
