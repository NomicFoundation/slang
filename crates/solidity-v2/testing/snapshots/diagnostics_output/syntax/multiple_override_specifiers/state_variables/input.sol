// SPDX-License-Identifier: MIT
pragma solidity *;

interface I {
    function testvar() external view returns (int);
}

contract X is I {
    int public override override testvar;
}
