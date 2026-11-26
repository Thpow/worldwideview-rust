# Flight Routes

WorldWideView Rust data-source package for `arcgis.ac1c3d94ad93.l0`.

ArcGIS FeatureServer layer 'Flight Routes' from 'Flight Routes'. Updated Routes of the FLIGHT bus

- ArcGIS item: https://www.arcgis.com/home/item.html?id=ac1c3d94ad9348a2a6e0fdaa9a638cc8
- Service: https://services.arcgis.com/6fiE7QkLWSPMd0N5/arcgis/rest/services/Flight_Routes/FeatureServer
- Layer: `Flight Routes` (`esriGeometryPolyline`)
- Owner: `rebecca.collins@temple.edu_Temple`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
