// SPDX-License-Identifier: MIT
pragma solidity *;

contract A {
    function m() private {}
}

contract B is A {
    modifier m() {
        _;
    }
}
