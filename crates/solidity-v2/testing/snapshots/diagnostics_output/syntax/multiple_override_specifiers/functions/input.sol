// SPDX-License-Identifier: MIT
pragma solidity *;

contract A {
    function test() public virtual {}
}

contract X is A {
    function test() public override override {}
}
