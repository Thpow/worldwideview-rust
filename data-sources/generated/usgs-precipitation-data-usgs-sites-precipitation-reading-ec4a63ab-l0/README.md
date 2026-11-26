# USGS precipitation data — USGS Sites Precipitation Reading

WorldWideView Rust data-source package for `arcgis.ec4a63ab023a.l0`.

ArcGIS FeatureServer layer 'USGS Sites Precipitation Reading' from 'USGS_precipitation_data'. USGS monitoring sites, with precipitation total for each site for the last 10 days.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=ec4a63ab023a438ca4d9e6a3515fc3e0
- Service: https://services1.arcgis.com/tIBLyYZX96jUntYm/arcgis/rest/services/USGS_precipitation_data/FeatureServer
- Layer: `USGS Sites Precipitation Reading` (`esriGeometryPoint`)
- Owner: `Nataliya1`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
