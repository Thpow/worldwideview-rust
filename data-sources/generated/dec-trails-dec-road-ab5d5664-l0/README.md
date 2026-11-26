# DEC Trails — DEC Road

WorldWideView Rust data-source package for `arcgis.ab5d56644a40.l0`.

ArcGIS FeatureServer layer 'DEC Road' from 'DEC Trails'. To provide a digital representation of transportation corridors on New York State DEC land.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=ab5d56644a404b41bac8d72f32017e4e
- Service: https://services6.arcgis.com/DZHaqZm9cxOD4CWM/arcgis/rest/services/DEC_Trails/FeatureServer
- Layer: `DEC Road` (`esriGeometryPolyline`)
- Owner: `NYSDEC_PUB`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
