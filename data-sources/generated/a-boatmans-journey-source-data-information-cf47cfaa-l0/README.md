# A Boatmans Journey Source Data — Information

WorldWideView Rust data-source package for `arcgis.cf47cfaa2461.l0`.

ArcGIS FeatureServer layer 'Information' from 'A Boatmans Journey Source Data'. This layer should not be used for any other purpose except as the source data for A Boatmans Journey StoryMap

- ArcGIS item: https://www.arcgis.com/home/item.html?id=cf47cfaa24614680acdd04fe6421c08a
- Service: https://services.arcgis.com/dYoxQ9gPdVpFX6Th/arcgis/rest/services/DigitalMap_Grand/FeatureServer
- Layer: `Information` (`esriGeometryPoint`)
- Owner: `WaterwaysIre`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
