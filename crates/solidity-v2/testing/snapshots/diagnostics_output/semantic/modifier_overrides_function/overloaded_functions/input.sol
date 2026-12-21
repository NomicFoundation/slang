// SPDX-License-Identifier: MIT
pragma solidity *;

contract A {
    function m() private {}

    function m(uint256) external {}
}

contract B is A {
    modifier m() {
        _;
    }
}
