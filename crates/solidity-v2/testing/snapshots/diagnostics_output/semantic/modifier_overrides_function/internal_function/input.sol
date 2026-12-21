// SPDX-License-Identifier: MIT
pragma solidity *;

contract A {
    function m() internal {}
}

contract B is A {
    modifier m() {
        _;
    }
}
