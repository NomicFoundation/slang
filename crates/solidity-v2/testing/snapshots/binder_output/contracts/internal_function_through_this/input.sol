pragma solidity *;

// `this` reaches only externally visible members. Naming an internal function
// through it is reported, but the reference still points at the function.
contract C {
    function g() internal {}

    function f() public {
        this.g();
    }
}
