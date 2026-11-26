# Hurricane Laura Track — Points

WorldWideView Rust data-source package for `arcgis.a0857ac524cc.l0`.

ArcGIS FeatureServer layer 'Hurricane Laura Track: Points' from 'Hurricane Laura Track'. NOAA/National Hurricane Center's (NHC) Tropical Cyclone Best Track for Hurricane Laura.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=a0857ac524cc4657ba0b46af01766073
- Service: https://services2.arcgis.com/C8EMgrsFcRFL6LrL/arcgis/rest/services/Hurricane_Laura_Track/FeatureServer
- Layer: `Hurricane Laura Track: Points` (`esriGeometryPoint`)
- Owner: `Tigist.Jima_noaa`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
