# R8 FAC Klamath Trinity System — Klamath Dams

WorldWideView Rust data-source package for `arcgis.f6fa2bf0fb8d.l0`.

ArcGIS FeatureServer layer 'Klamath_Dams' from 'R8 FAC Klamath_Trinity System_WFL1'. Layers for the Klamath/Trinity web map. These layers include location of dams, polyline layer of Klamath/Trinity basin and transect breaks of Arcata U.S. Fish and Wildlife Service Fisheries and Aquatic Conservation Program's escapement monitoring. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=f6fa2bf0fb8d4bb3acf6d1405af3119d
- Service: https://services.arcgis.com/QVENGdaPbd4LUkLV/arcgis/rest/services/Klamath_Trinity_System_WFL1/FeatureServer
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
