// SPDX-License-Identifier: MIT
pragma solidity *;

contract A {
    function m() external {}
}

contract B is A {
    // Only the name is compared.
    modifier m(uint256 x) {
        _;
    }
}
