// SPDX-License-Identifier: MIT
pragma solidity *;

contract A {
    function f() public virtual {}
}

contract B {
    function f() public virtual {}
}

contract C is A, B {
    // Declares another 'f', so both inherited 'f()' are still ambiguous.
    function f(uint) public {}
}
