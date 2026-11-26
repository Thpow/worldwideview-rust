# R8 FAC Klamath Basin — Klamath Dams

WorldWideView Rust data-source package for `arcgis.b618e743ade3.l0`.

ArcGIS FeatureServer layer 'Klamath_Dams' from 'R8 FAC Klamath Basin_WFL1'. Layers for the Klamath Basin web map. These layers include location of dams, polyline layer of Klamath mainstem and transect breaks of Arcata U.S. Fish and Wildlife Service Fisheries and Aquatic Conservation Program's escapement monitoring. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=b618e743ade34eafa5a3b27409ead2f2
- Service: https://services.arcgis.com/QVENGdaPbd4LUkLV/arcgis/rest/services/Klamath_Basin_WFL1/FeatureServer
- Layer: `Klamath_Dams` (`esriGeometryPoint`)
- Owner: `samantha_adams@fws.gov_fws`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
