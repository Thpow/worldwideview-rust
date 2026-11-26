# Airport — Noise Contours

WorldWideView Rust data-source package for `arcgis.68fce90f6d45.l0`.

ArcGIS FeatureServer layer 'Noise Contours' from 'Airport'. Airport related data layers for buffers, runways and zones.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=68fce90f6d45402189cf169c919f6b4a
- Service: https://services9.arcgis.com/Z65sx307Hunxj6eq/arcgis/rest/services/Airport/FeatureServer
- Layer: `Noise Contours` (`esriGeometryPolyline`)
- Owner: `Amador_Planning`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
