cmake_minimum_required(VERSION 3.21)
project(KeyBindAtlas VERSION 0.1.0 LANGUAGES CXX)

find_package(Qt6 6.5 REQUIRED COMPONENTS Gui Qml Quick QuickControls2 QuickDialogs2)
qt_standard_project_setup(REQUIRES 6.5)

add_library(keybindatlas_desktop STATIC
    ui/AtlasController.cpp ui/AtlasController.h
    ui/CliProcess.cpp ui/CliProcess.h
    ui/KeyFormatter.cpp ui/KeyFormatter.h
)
target_compile_features(keybindatlas_desktop PUBLIC cxx_std_17)
target_link_libraries(keybindatlas_desktop PUBLIC Qt6::Gui)
target_include_directories(keybindatlas_desktop PUBLIC ui)

set(atlas_qml_files
    ui/Main.qml
    ui/Theme.qml
    ui/AppText.qml
    ui/ActionButton.qml
    ui/AtlasMark.qml
    ui/ActionPreview.qml
    ui/BindingEditor.qml
    ui/BindingsPage.qml
    ui/CaptureButton.qml
    ui/ConfirmSheet.qml
    ui/KeyCaps.qml
    ui/KeyboardDeck.qml
    ui/KeyTile.qml
    ui/PageHeading.qml
    ui/Panel.qml
    ui/PickList.qml
    ui/ProfilesPage.qml
    ui/SettingsPage.qml
    ui/SheetDialog.qml
    ui/SheetField.qml
    ui/StepEditor.qml
    ui/TestPage.qml
)
foreach(file IN LISTS atlas_qml_files)
    get_filename_component(asset_name "${file}" NAME)
    set_source_files_properties("${file}" PROPERTIES QT_RESOURCE_ALIAS "${asset_name}")
endforeach()
set_source_files_properties(ui/Theme.qml PROPERTIES QT_QML_SINGLETON_TYPE TRUE)

qt_add_library(keybindatlas_qml STATIC)
qt_add_qml_module(keybindatlas_qml
    URI KeyBindAtlas
    VERSION 1.0
    OUTPUT_DIRECTORY "${CMAKE_CURRENT_BINARY_DIR}/qml/KeyBindAtlas"
    IMPORT_PATH "${CMAKE_CURRENT_BINARY_DIR}/qml"
    QML_FILES ${atlas_qml_files}
)
target_link_libraries(keybindatlas_qml PRIVATE Qt6::Quick Qt6::QuickControls2 Qt6::QuickDialogs2)

qt_add_executable(KeyBindAtlas ui/main.cpp)
set_target_properties(KeyBindAtlas PROPERTIES
    RUNTIME_OUTPUT_DIRECTORY "${CMAKE_CURRENT_BINARY_DIR}"
)
target_link_libraries(KeyBindAtlas PRIVATE
    keybindatlas_desktop keybindatlas_qmlplugin Qt6::Quick Qt6::QuickControls2 Qt6::QuickDialogs2
)

include(CTest)
if(BUILD_TESTING)
    find_package(Qt6 6.5 REQUIRED COMPONENTS Test)
    qt_add_executable(KeyBindAtlasDesktopTests ui/tests/DesktopTests.cpp)
    target_link_libraries(KeyBindAtlasDesktopTests PRIVATE
        keybindatlas_desktop keybindatlas_qmlplugin Qt6::Quick Qt6::QuickControls2 Qt6::QuickDialogs2 Qt6::Test
    )
    add_test(NAME desktop-tests COMMAND KeyBindAtlasDesktopTests)

    add_test(NAME desktop-smoke COMMAND KeyBindAtlas --smoke-test)
    set_tests_properties(desktop-tests desktop-smoke PROPERTIES
        ENVIRONMENT "QT_QPA_PLATFORM=offscreen;QT_QUICK_BACKEND=software"
    )
endif()
