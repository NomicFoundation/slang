// SPDX-License-Identifier: MIT
pragma solidity *;

// A free `pure` function reads the environment.
function f() pure returns (address) {
    return msg.sender;
}
