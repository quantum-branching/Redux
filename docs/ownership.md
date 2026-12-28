# Ownership Philosophy

### **Primitive versus non-primitive types**

Primitive values:

* Do not have ownership in the same sense as objects.  
* Can be freely copied and assigned.  
* Can be manipulated directly.  

Non-primitive values:

* Are tangible objects.  
* Always have an owner.  
* Every non-primitive variable owns an object.  
* Have lifetimes associated with their owners.  
* Cannot be freely reassigned like primitive values.  

### **Lifetimes**

* An object's lifetime is determined by its owner.  
* An object is allocated when its owning variable enters existence.  
* An object is deallocated when its owner leaves scope.  
* Nested objects have lifetimes tied to their containing object.  

### **Zero initialization**

Newly created non-primitive objects begin with zero-initialized memory.

An apparently uninitialized object therefore still has a defined initial state.

This allows initialization to emerge naturally from ordinary modification functions.

### **Modification**

A non-primitive object can only be modified by a function that returns that object.

The return gives the function permission to modify the object, and the object returns to its original owner.

A function receiving an object without returning it can only read it.

# Ownership rules

* Every non-primitive variable owns an object.  
* Objects are initialized to zero.  
* An object's lifetime is tied to its owner's scope.  
* Objects are destroyed when their owner leaves scope.  
* Objects can contain other objects, whose lifetimes are tied to the containing object.  
* Functions can inspect objects without consuming them.  
* Functions can modify objects only when those objects are returned.  
* Modified objects must be returned to their original owners.  
* Functions cannot return non-primitive objects that weren't among their original arguments.  
* Local objects cannot escape their owning scope.


