# The 2017 Atlantic Hurricane season (to October 16th) — Harvey pts

WorldWideView Rust data-source package for `arcgis.34d40ea29026.l0`.

ArcGIS FeatureServer layer 'Harvey_pts' from 'The 2017 Atlantic Hurricane season (to October 16th)'. Hurricane tracks for some noteworthy storms up to mid-October 2017.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=34d40ea290264dc8a8cf90f9283e197c
- Service: https://services.arcgis.com/XSeYKQzfXnEgju9o/arcgis/rest/services/The_2017_Atlantic_Hurricane_season_(to_October_16th)/FeatureServer
- Layer: `Harvey_pts` (`esriGeometryPoint`)
- Owner: `Katie_Education`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
