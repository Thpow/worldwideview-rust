# Pseudo Spectral Acceleration (PSA) Sa(0.3s) Last 30 Days - Earth Sciences NZ Shaking Layers

WorldWideView Rust data-source package for `arcgis.06e1617301a8.l0`.

ArcGIS FeatureServer layer 'psa03_contours' from 'Pseudo Spectral Acceleration (PSA) Sa(0.3s) Last 30 Days - Earth Sciences NZ Shaking Layers'. This service presents Earth Sciences NZ Shaking Layers information from recent earthquakes with a recorded intensity above MMI 4.0 for the last 30 days. The layer includes the official PSA information.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=06e1617301a841fa998f3ff07a31e038
- Service: https://services2.arcgis.com/X3qSy0bYVFfbfwMe/arcgis/rest/services/ac1555/FeatureServer
- Layer: `psa03_contours` (`esriGeometryPolygon`)
- Owner: `GNS_GeoNet`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
