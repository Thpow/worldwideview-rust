# COVID_Vaccine_Counties: COVID_Vaccine_Counties

WorldWideView Rust data-source package for `arcgis.e5a34f7e4e54.l0`.

ArcGIS FeatureServer layer 'COVID_Vaccine_Counties' from 'COVID_Vaccine_Counties'. U.S. Counties provides boundaries that are consistent with state, tract, and block group data sets.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=e5a34f7e4e544acab5d78bbda8897710
- Service: https://services.arcgis.com/G5stDUM5AyTfe9DI/arcgis/rest/services/COVID_Vaccine_Counties/FeatureServer
- Layer: `COVID_Vaccine_Counties` (`esriGeometryPolygon`)
- Owner: `cmettenbrink27`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
