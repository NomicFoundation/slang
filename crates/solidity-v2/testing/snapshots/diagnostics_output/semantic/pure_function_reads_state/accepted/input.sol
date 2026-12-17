// SPDX-License-Identifier: MIT
pragma solidity *;

// None of these reads the state or the environment.
library L {
    function constantOf(uint256[] storage items) internal pure returns (uint256[] storage) {
        return items;
    }
}

contract C {
    struct S {
        uint256 member;
    }

    uint256 constant CONSTANT = 1;
    uint256 immutable numberLiteral = 2 * 3 + 1;
    uint256[2] fixedSizeArray;

    function parameters(S memory s, uint256[] calldata items) public pure returns (uint256) {
        s.member = items[0];
        return s.member + items.length;
    }

    function constants() public pure returns (uint256) {
        return CONSTANT + numberLiteral;
    }

    function fixedLength(uint256[2] storage items) internal pure returns (uint256) {
        return items.length;
    }

    function callData() public pure returns (bytes calldata, bytes4) {
        return (msg.data, msg.sig);
    }

    function selector() public pure returns (bytes4) {
        return this.constants.selector;
    }

    function calls(address a) public pure returns (bytes32) {
        constants();
        return keccak256(abi.encode(a, type(uint256).max, type(C).name));
    }

    function storagePointer(uint256[] storage items) internal pure returns (uint256[] storage) {
        return L.constantOf(items);
    }

    function inlineAssembly() public pure returns (uint256 r) {
        assembly {
            function double(x) -> y {
                y := add(x, x)
            }
            mstore(0, calldataload(0))
            r := double(mload(0))
        }
    }
}
