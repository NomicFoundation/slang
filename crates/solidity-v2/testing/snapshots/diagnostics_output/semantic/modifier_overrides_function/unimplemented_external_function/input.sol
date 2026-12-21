// SPDX-License-Identifier: MIT
pragma solidity *;

abstract contract A {
    function m() external virtual;
}

abstract contract B is A {
    modifier m() {
        _;
    }
}
