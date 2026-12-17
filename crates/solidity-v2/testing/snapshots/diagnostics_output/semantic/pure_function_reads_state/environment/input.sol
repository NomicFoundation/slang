// SPDX-License-Identifier: MIT
pragma solidity *;

// A `pure` function reads the environment.
contract C {
    function blockMembers() public pure returns (address, uint256, uint256, uint256) {
        return (block.coinbase, block.gaslimit, block.number, block.timestamp);
    }

    function blockHash() public pure returns (bytes32) {
        return blockhash(0);
    }

    function message() public pure returns (address) {
        return msg.sender;
    }

    function transaction() public pure returns (uint256, address) {
        return (tx.gasprice, tx.origin);
    }

    function gas() public pure returns (uint256) {
        return gasleft();
    }

    function account(address a) public pure returns (uint256, uint256) {
        return (a.balance, a.code.length);
    }

    function ownAddress() public pure returns (address) {
        return address(this);
    }
}
