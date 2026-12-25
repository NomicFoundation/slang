// SPDX-License-Identifier: MIT
pragma solidity *;

interface I {
    function m() external;
}

abstract contract C is I {
    modifier m() {
        _;
    }
}
