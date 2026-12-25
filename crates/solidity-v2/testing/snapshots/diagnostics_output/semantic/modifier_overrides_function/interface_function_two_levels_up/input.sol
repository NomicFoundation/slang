// SPDX-License-Identifier: MIT
pragma solidity *;

interface I {
    function m() external;
}

interface J is I {}

abstract contract C is J {
    modifier m() {
        _;
    }
}
