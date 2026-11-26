# ACTGOV Rare Plants Habitat — ACT Rare Plant Habitat

WorldWideView Rust data-source package for `arcgis.ae20dfc2cb11.l0`.

ArcGIS FeatureServer layer 'ACT Rare Plant Habitat' from 'ACTGOV Rare Plants Habitat'. Locations of plant species that are of conservation interest or listed as threatened in the ACT. Records have been generalised to the ACT grid template (500m), however are still considered sensitive until generalised beyond the species level.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=ae20dfc2cb114a258f389838c4aa9da7
- Service: https://services1.arcgis.com/E5n4f1VY84i0xSjy/arcgis/rest/services/ACTGOV_Rare_Plants_Habitat/FeatureServer
- Layer: `ACT Rare Plant Habitat` (`esriGeometryPolygon`)
- Owner: `environment_ACTGOV`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
