# GMP — Potential Ground Rupture Areas

WorldWideView Rust data-source package for `arcgis.840ec564882e.l2`.

ArcGIS FeatureServer layer 'Potential Ground Rupture Areas' from 'GMP'. Ground Movement Potential, fr. Cotton, Shires. Displays regions of instable or potentially unstable areas, intended to help constrain risk and future development. Dashed areas are known faults where surface rupture is likely in a seismic event. Single fused layer, Web Mercator projection.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=840ec564882e4c56aaea3fda7ca3f3b3
- Service: https://services3.arcgis.com/rExmJXzTylAKURvh/arcgis/rest/services/GMP/FeatureServer
- Layer: `Potential Ground Rupture Areas` (`esriGeometryPolygon`)
- Owner: `patrickk_Saratoga`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
