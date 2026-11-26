# DEC Freshwater Wetlands — Wetland check

WorldWideView Rust data-source package for `arcgis.6968c1faed36.l0`.

ArcGIS FeatureServer layer 'Wetland_check' from 'DEC Freshwater Wetlands'. To provide a faithful representation of official New York State regulatory freshwater wetlands maps for GIS resource analysis at scales equal to the 1 to 24,000 scale of original mapping or smaller scales (e.g., 1 to 100,000 scale).

- ArcGIS item: https://www.arcgis.com/home/item.html?id=6968c1faed364bf28b296ecec8975c03
- Service: https://services3.arcgis.com/0dC3T96jvK0z64NH/arcgis/rest/services/DEC_Wetlands/FeatureServer
- Layer: `Wetland_check` (`esriGeometryPolygon`)
- Owner: `corey.metz`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
