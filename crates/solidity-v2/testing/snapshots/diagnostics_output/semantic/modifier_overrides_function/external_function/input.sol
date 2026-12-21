// SPDX-License-Identifier: MIT
pragma solidity *;

contract A {
    function m() external {}
}

contract B is A {
    modifier m() {
        _;
    }
}
