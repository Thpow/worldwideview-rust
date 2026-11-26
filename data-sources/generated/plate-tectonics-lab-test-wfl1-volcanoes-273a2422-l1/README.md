# Plate Tectonics Lab Test — Volcanoes

WorldWideView Rust data-source package for `arcgis.273a242293db.l1`.

ArcGIS FeatureServer layer 'Volcanoes' from 'Plate Tectonics Lab Test_WFL1'. 2nd attempt at web map for my students

- ArcGIS item: https://www.arcgis.com/home/item.html?id=273a242293db4b778196570cb1cedcc5
- Service: https://services3.arcgis.com/JZPV2YrVldupBOMH/arcgis/rest/services/Plate_Tectonics_Lab_Test_WFL1/FeatureServer
- Layer: `Volcanoes` (`esriGeometryPoint`)
- Owner: `scott.reinemann_sinclair`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
