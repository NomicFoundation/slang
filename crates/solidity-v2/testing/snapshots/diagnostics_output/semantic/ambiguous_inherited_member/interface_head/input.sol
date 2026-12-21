// SPDX-License-Identifier: MIT
pragma solidity *;

interface I {
    function f() external;
}

interface J {
    function f() external;
}

interface K is I, J {}
