# Transportation Plan — Neighborhood Avenue

WorldWideView Rust data-source package for `arcgis.219797ad3cdc.l63`.

ArcGIS FeatureServer layer 'Neighborhood Avenue' from 'Transportation Plan'. Transportation plan data from 2022 Envision Taylor Comprehensive Plan. Updated in March 2025 to reflect the March 2023 2nd Amendment Adoption.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=219797ad3cdc490ba75c4a08c7413158
- Service: https://services7.arcgis.com/SQVxkeGOcRYhZqOD/arcgis/rest/services/2022_Transportation_Plan/FeatureServer
- Layer: `Neighborhood Avenue` (`esriGeometryPolyline`)
- Owner: `CityOfTaylorGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
