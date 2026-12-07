pragma solidity *;

// A value of a contract type reaches only externally visible members. Naming an
// internal one through it is reported, but the reference still points at it.
contract A {
    uint256 internal x;
}

contract B {
    function f(A a) public view {
        a.x;
    }
}
