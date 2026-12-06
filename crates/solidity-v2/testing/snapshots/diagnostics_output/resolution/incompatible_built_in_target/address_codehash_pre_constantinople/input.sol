// SPDX-License-Identifier: MIT
pragma solidity *;

contract C {
    function f() public view returns (bytes32) {
        // https://github.com/argotorg/solidity/blob/v0.8.0/test/libsolidity/syntaxTests/types/address/codehash_before_constantinople.sol
        // `<address>.codehash` was introduced in Constantinople.
        return address(this).codehash;
    }
}
