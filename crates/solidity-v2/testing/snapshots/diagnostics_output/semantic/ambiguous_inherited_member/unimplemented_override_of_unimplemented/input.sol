// SPDX-License-Identifier: MIT
pragma solidity *;

interface I {
    function f() external;
}

interface J is I {
    function f() external override;
}

abstract contract C is I, J {}
