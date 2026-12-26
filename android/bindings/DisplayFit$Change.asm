classWriter.visit(V11, ACC_ABSTRACT | ACC_INTERFACE, "app/kabewe/engine/DisplayFit$Change", null, "java/lang/Object", null);
classWriter.visitNestHost("app/kabewe/engine/DisplayFit");
classWriter.visitInnerClass("app/kabewe/engine/DisplayFit$Change", "app/kabewe/engine/DisplayFit", "Change", ACC_STATIC | ACC_ABSTRACT | ACC_INTERFACE);
{
methodVisitor = classWriter.visitMethod(ACC_PUBLIC | ACC_ABSTRACT, "set", "(I)V", null, null);
methodVisitor.visitEnd();
}
