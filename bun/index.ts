import Stack from "stack"
import * as hello from "./hello.st"
const stack = new Stack();

hello.fill(stack)
console.log(stack.feed)
prompt('')
hello.reverse(stack)
console.log(stack.feed)
