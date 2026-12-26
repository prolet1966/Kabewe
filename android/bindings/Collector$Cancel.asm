classWriter.visit(V11, ACC_ABSTRACT | ACC_INTERFACE, "app/kabewe/engine/Collector$Cancel", null, "java/lang/Object", null);
classWriter.visitNestHost("app/kabewe/engine/Collector");
classWriter.visitInnerClass("app/kabewe/engine/Collector$Cancel", "app/kabewe/engine/Collector", "Cancel", ACC_STATIC | ACC_ABSTRACT | ACC_INTERFACE);
{
methodVisitor = classWriter.visitMethod(ACC_PUBLIC | ACC_ABSTRACT, "stopped", "()Z", null, null);
methodVisitor.visitEnd();
}
