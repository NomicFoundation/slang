// SPDX-License-Identifier: MIT
pragma solidity *;

contract A {
    function m() public {}
}

contract B is A {
    modifier m() {
        _;
    }
}
