// SPDX-License-Identifier: MIT
pragma solidity *;

// Reading is allowed in a `view` function, and everything in a non-payable one.
contract D {}

contract C {
    event E();

    uint256 x;
    uint256[] items;

    modifier writes() {
        x = 1;
        _;
    }

    function reads(address a) public view returns (uint256) {
        return x + items[0] + items.length + a.balance + block.timestamp;
    }

    function writesMemory() public view returns (uint256[] memory copy) {
        copy = items;
        copy[0] = x;
    }

    function readsPlaceOfPointer() internal view returns (uint256) {
        uint256[] storage pointer = items;
        pointer = items;
        return pointer[0];
    }

    function modifies(address a) public writes returns (D) {
        x = 1;
        items.push(x);
        emit E();
        (bool success, ) = a.call("");
        require(success);
        assembly {
            sstore(0, 1)
        }
        return new D();
    }
}
