# Interactive Map — Offices

WorldWideView Rust data-source package for `arcgis.bf4c3163b010.l1`.

ArcGIS FeatureServer layer 'Offices' from 'InteractiveMap_gdb'. Service area, board districts, offices and contact information, and all overhead, underground, and transmission lines managed by Garkane Energy Cooperative.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=bf4c3163b01046e395bd9256278acadc
- Service: https://services9.arcgis.com/TsveFpmwVn45cmWi/arcgis/rest/services/InteractiveMap_gdb/FeatureServer
- Layer: `Offices` (`esriGeometryPoint`)
- Owner: `GarkaneEnergy`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
