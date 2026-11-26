# Grouse PHM Aonly V2

WorldWideView Rust data-source package for `arcgis.1e251ce816d0.l0`.

ArcGIS FeatureServer layer 'GrousePHMAonlyV2' from 'GrousePHMAonlyV2'. This dataset represents the consolidated submissions of GRSG habitat management areas from each individual BLM ARMP & ARMPA/Records of Decision (ROD) and is current as of April 2019. These data were submitted to the BLM’s Wildlife Habitat Spatial Analysis Lab as follows: Colorado: January 2016 Idaho: Habitat within the Idaho political state boundar

- ArcGIS item: https://www.arcgis.com/home/item.html?id=1e251ce816d04b7ca3ad5ac917f4c1e8
- Service: https://services9.arcgis.com/9zsULJeyrUBZlYEV/arcgis/rest/services/GrousePHMAonlyV2/FeatureServer
- Layer: `GrousePHMAonlyV2` (`esriGeometryPolygon`)
- Owner: `westernpriorities`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
