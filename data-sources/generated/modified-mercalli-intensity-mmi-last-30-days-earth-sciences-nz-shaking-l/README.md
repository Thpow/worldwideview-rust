# Modified Mercalli Intensity (MMI) Last 30 Days - Earth Sciences NZ Shaking Layers — intensities

WorldWideView Rust data-source package for `arcgis.987481c6a532.l0`.

ArcGIS FeatureServer layer 'intensities' from 'Modified Mercalli Intensity (MMI) Last 30 Days - Earth Sciences NZ Shaking Layers'. This service presents Earth Sciences NZ Shaking Layers information from recent earthquakes with a recorded intensity above MMI 4.0 for the last 30 days. The layer includes the official MMI Intensity Scale colors from the GeoNet website.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=987481c6a53245e7ad8b13ec404e7402
- Service: https://services2.arcgis.com/X3qSy0bYVFfbfwMe/arcgis/rest/services/a65e20/FeatureServer
- Layer: `intensities` (`esriGeometryPolygon`)
- Owner: `GNS_GeoNet`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
