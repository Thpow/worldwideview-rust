# Munis Data Access — Muni Data Access

WorldWideView Rust data-source package for `arcgis.d07dedb3bb12.l0`.

ArcGIS FeatureServer layer 'Muni_Data_Access' from 'Munis_Data_Access'. Municipalities from which SLCPD has permission to access data.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=d07dedb3bb1245a5a53e7dd9ae570366
- Service: https://services2.arcgis.com/w657bnjzrjguNyOy/arcgis/rest/services/Munis_Data_Access/FeatureServer
- Layer: `Muni_Data_Access` (`esriGeometryPolygon`)
- Owner: `opendata_stlco`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
