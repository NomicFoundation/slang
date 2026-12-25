// SPDX-License-Identifier: MIT
pragma solidity *;

contract A {
    function f() internal virtual {}
}

contract B is A {
    uint256 internal override f;
}
