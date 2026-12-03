// SPDX-License-Identifier: MIT
pragma solidity *;

contract C {
    // The function type greedily takes the attributes, so everything after the
    // repeated visibility belongs to the state variable. A mutability is not
    // valid there.
    function() external public payable x;
}
