# Utilities Water System — Safety Hydrants

WorldWideView Rust data-source package for `arcgis.bf1da4109dd4.l0`.

ArcGIS FeatureServer layer 'Safety Hydrants' from 'Utilities Water System'. Water infrastructure locations within the Bellevue service area.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=bf1da4109dd44e6b90f32af9299c00cc
- Service: https://services1.arcgis.com/EYzEZbDhXZjURPbP/arcgis/rest/services/Utilities_Water_System/FeatureServer
- Layer: `Safety Hydrants` (`esriGeometryPoint`)
- Owner: `gisdba_cobgis`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
