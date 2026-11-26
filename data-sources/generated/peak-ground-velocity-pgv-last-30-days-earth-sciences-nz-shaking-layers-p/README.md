# Peak Ground Velocity (PGV) Last 30 Days - Earth Sciences NZ Shaking Layers — pgv contours

WorldWideView Rust data-source package for `arcgis.e866cd7c0155.l0`.

ArcGIS FeatureServer layer 'pgv_contours' from 'Peak Ground Velocity (PGV) Last 30 Days - Earth Sciences NZ Shaking Layers'. This service presents Earth Sciences NZ Shaking Layers information from recent earthquakes with a recorded intensity above MMI 4.0 for the last 30 days. The layer includes the official PGV information.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=e866cd7c01554059a021ee9feb4eeff1
- Service: https://services2.arcgis.com/X3qSy0bYVFfbfwMe/arcgis/rest/services/a65fc7/FeatureServer
- Layer: `pgv_contours` (`esriGeometryPolygon`)
- Owner: `GNS_GeoNet`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
