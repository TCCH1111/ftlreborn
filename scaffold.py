import os

# 定义文件结构树
# 键为文件名/文件夹名，值为子结构（如果是文件夹）或 None（如果是文件）
structure = {
    "src": {
        "main.rs": None,
        "lib.rs": None,
        "core": {
            "mod.rs": None, "state.rs": None, "input.rs": None,
            "math": {
                "mod.rs": None, "control.rs": None, "orbital.rs": None, "geometry.rs": None
            },
            "time.rs": None, "events.rs": None, "audio.rs": None, 
            "localization.rs": None, "async_tasks.rs": None, "signals.rs": None,
            "task_pool.rs": None, "bridge.rs": None, "diagnostics.rs": None,
            "logger.rs": None, "physics.rs": None, "schedule.rs": None, "audio_spatial.rs": None
        },
        "data": {
            "mod.rs": None, "persistence.rs": None, "settings.rs": None, "dtos.rs": None,
            "assets.rs": None, "registry.rs": None, "configs.rs": None, 
            "id_mapping.rs": None, "legends.rs": None, "mods.rs": None, 
            "dynamic_properties.rs": None,
            "templates": {
                "ship_blueprints.rs": None, "structures.rs": None, "characters.rs": None
            },
            "definitions": {
                "materials.rs": None, "items.rs": None, "recipes.rs": None, "constructs.rs": None
            },
            "database.rs": None, "scripting_api.rs": None
        },
        "world": {
            "mod.rs": None, "spatial_index.rs": None, "time_weather.rs": None, "fluids_sim.rs": None
        },
        "dev_tools": {
            "mod.rs": None, "debug_ui.rs": None, "cheats.rs": None
        },
        "gameplay": {
            "mod.rs": None,
            "mechanics": {
                "mod.rs": None, "damage.rs": None, "sociology.rs": None, "thermodynamics.rs": None
            },
            "blueprints": {
                "mod.rs": None, "requirements.rs": None, "ghost.rs": None
            },
            "medical": {
                "mod.rs": None, "anatomy.rs": None, "body_parts.rs": None, "tissues.rs": None,
                "wounds.rs": None, "symptoms.rs": None, "prosthetics.rs": None, "treatment.rs": None, "effects.rs": None
            },
            "realism": {
                "mod.rs": None, "spoilage.rs": None, "fluids.rs": None, "weather_fx.rs": None
            },
            "ai": {
                "mod.rs": None, "components.rs": None, "planner.rs": None, "utility.rs": None,
                "local_nav": {
                    "jps.rs": None, "avoidance.rs": None
                },
                "task": {
                    "definitions.rs": None, "assigner.rs": None, "state_snapshot.rs": None
                }
            },
            "constructs": {
                "mod.rs": None, "definition.rs": None, "frames.rs": None, "parts.rs": None,
                "vehicle_sim.rs": None, "components.rs": None, "graph_algorithms.rs": None,
                "installation.rs": None, "synchronizer.rs": None, "grid_graph.rs": None, "events.rs": None,
                "grid_logic": {
                    "power_grid.rs": None, "fluid_grid.rs": None, "data_grid.rs": None,
                    "structural.rs": None, "mechanics.rs": None
                },
                "systems": {
                    "movement.rs": None, "flight_control.rs": None, "machines.rs": None,
                    "visuals.rs": None, "damage.rs": None, "atmosphere.rs": None
                }
            },
            "combat": {
                "damage_system.rs": None, "projectiles.rs": None, "weapons.rs": None
            },
            "economy": {
                "mod.rs": None, "market.rs": None, "trade_routes.rs": None, "cargo_generation.rs": None, "contracts.rs": None
            },
            "narrative": {
                "mod.rs": None, "chronicle.rs": None, "storyteller.rs": None, "grammars.rs": None, "quests.rs": None
            },
            "history_sim": {
                "mod.rs": None, "simulator.rs": None, "figures.rs": None, "artifacts.rs": None, "sites.rs": None
            },
            "vfx": {
                "mod.rs": None, "explosions.rs": None, "emitters.rs": None, "shaders.rs": None, "post_process.rs": None
            },
            "missions": {
                "mod.rs": None, "components.rs": None, "generator.rs": None, "tracker.rs": None
            },
            "research": {
                "mod.rs": None, "tree.rs": None, "systems.rs": None
            },
            "inventory": {
                "mod.rs": None, "components.rs": None, "resources.rs": None, "systems.rs": None
            },
            "faction": {
                "mod.rs": None, "components.rs": None, "relations.rs": None
            },
            "objects": {
                "mod.rs": None, "debris.rs": None, "asteroid.rs": None
            },
            "crew": {
                "mod.rs": None, "psychology.rs": None, "social.rs": None, "definition.rs": None, "events.rs": None
            }
        },
        "galaxy": {
            "mod.rs": None, "simulation_lod.rs": None, "sectors.rs": None, "background_sim.rs": None,
            "astrogation": {
                "mod.rs": None, "pathfinding.rs": None, "astrogation.rs": None, "starmap.rs": None
            },
            "floating_origin.rs": None, "orbital.rs": None,
            "gen": {
                "mod.rs": None, "stellar.rs": None,
                "planet.rs": None, # 注意：这是一个文件还是文件夹？假设是文件夹包含子模块
                "planet": { # 修正：planet下面有子模块，所以它应该是个文件夹
                    "terrain.rs": None, "climate.rs": None, "geology.rs": None, "biomes.rs": None
                }
            }
        },
        "interaction": {
            "mod.rs": None,
            "camera": {
                "mod.rs": None, "rts.rs": None, "flight.rs": None, "galaxy.rs": None
            },
            "selection.rs": None, "editor.rs": None, "order.rs": None, "charting.rs": None
        },
        "ui": {
            "mod.rs": None, "theme.rs": None, "widgets.rs": None,
            "screens": {}, # 只是目录
            "hud.rs": None, "binding.rs": None, "view_models": {}, 
            "gizmos": {
                "selection_box.rs": None, "path_line.rs": None, "blueprint_preview.rs": None
            },
            "input_context.rs": None,
            "input_context": {
                 "main_menu.rs": None, "settings_menu.rs": None, "loading_screen.rs": None
            },
            "context_menu": {
                "logic.rs": None
            },
            "panels": {
                "crew.rs": None, "navigation.rs": None, "narrative.rs": None, "setting.rs": None,
                "time_control.rs": None, "ship_editor.rs": None, "construction.rs": None,
                "health_status.rs": None, "vehicle_modify.rs": None, "legends_viewer.rs": None, "starmap.rs": None
            }
        }
    }
}

def create_structure(base_path, struct):
    for name, content in struct.items():
        path = os.path.join(base_path, name)
        
        if isinstance(content, dict):
            # 是文件夹
            os.makedirs(path, exist_ok=True)
            print(f"Creating Dir:  {path}")
            create_structure(path, content)
            
            # 自动生成 mod.rs 内容
            mod_file = os.path.join(path, "mod.rs")
            # 只有当该文件夹下有 mod.rs 定义，或者它是 Rust 模块文件夹时才写入
            # 这里逻辑是：如果文件夹里有 .rs 文件或子文件夹，就尝试生成/更新 mod.rs
            
            modules = []
            for sub_name, sub_content in content.items():
                if sub_name == "mod.rs": continue
                
                mod_name = ""
                if sub_name.endswith(".rs"):
                    mod_name = sub_name[:-3]
                elif isinstance(sub_content, dict):
                    # 如果是文件夹，且该文件夹内有 mod.rs，则它也是一个模块
                    if "mod.rs" in sub_content or any(k.endswith('.rs') for k in sub_content):
                        mod_name = sub_name
                
                if mod_name:
                    modules.append(f"pub mod {mod_name};")
            
            # 如果存在 mod.rs 条目 或者 我们推断出这里应该是模块
            if "mod.rs" in content or len(modules) > 0:
                 with open(mod_file, "w", encoding="utf-8") as f:
                    f.write("\n".join(modules))
                    print(f"  -> Generated mod.rs for {name}")

        else:
            # 是文件
            if not os.path.exists(path):
                with open(path, "w", encoding="utf-8") as f:
                    if name == "main.rs":
                        f.write("use bevy::prelude::*;\n\nfn main() {\n    App::new().run();\n}\n")
                    elif name == "lib.rs":
                        # lib.rs 特殊处理，暴露顶层模块
                        pass 
                    else:
                        f.write(f"// Module: {name[:-3]}\n")
                print(f"Created File:  {path}")

# 执行
root_dir = os.getcwd()
print(f"Scaffolding Rust project in: {root_dir}")
create_structure(root_dir, structure)

# 单独修正 lib.rs 和 src/mod.rs (如果有的话)
# 收集 src 下的一级目录写入 lib.rs
src_path = os.path.join(root_dir, "src")
lib_path = os.path.join(src_path, "lib.rs")
main_path = os.path.join(src_path, "main.rs")

if os.path.exists(src_path):
    top_level_mods = []
    for item in structure["src"]:
        if item not in ["main.rs", "lib.rs"]:
             # 假设 src 下的文件夹都是一级模块
            mod_name = item.replace(".rs", "")
            top_level_mods.append(f"pub mod {mod_name};")
    
    if os.path.exists(lib_path):
        with open(lib_path, "w", encoding="utf-8") as f:
             f.write("\n".join(top_level_mods))
             print("  -> Updated src/lib.rs with top-level modules.")
    
    if os.path.exists(main_path):
         with open(main_path, "w", encoding="utf-8") as f:
             f.write("use bevy::prelude::*;\n\n")
             # f.write("use my_project_name::*;\n\n") 
             f.write("fn main() {\n    App::new()\n        .add_plugins(DefaultPlugins)\n        // .add_plugins(core::CorePlugin)\n        .run();\n}\n")
             print("  -> Reset src/main.rs")

print("\nDone! File structure created.")