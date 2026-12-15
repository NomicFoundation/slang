pragma solidity *;

// `this` in a library reaches none of its functions, not even a public one.
// Naming one through it is reported, but the reference still points at the
// function.
library L {
    function g() public pure {}

    function f() public view {
        this.g;
    }
}
