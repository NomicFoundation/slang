// SPDX-License-Identifier: MIT
pragma solidity *;

interface I {
    function f() external;
}

interface J {
    function f() external;
}

contract C is I, J {
    // From 0.8.8 overriding interface functions needs no 'override', but
    // overriding two of them still needs the list.
    function f() external {}
}
