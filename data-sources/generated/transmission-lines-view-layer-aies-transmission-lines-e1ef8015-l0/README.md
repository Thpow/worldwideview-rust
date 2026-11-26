# Transmission Lines View Layer — AIES Transmission Lines

WorldWideView Rust data-source package for `arcgis.e1ef8015147f.l0`.

ArcGIS FeatureServer layer 'AIES_Transmission_Lines' from 'Transmission Lines View Layer'. Polyline layer showing transmission lines comprising the Alberta Interconnected Electric System (AIES). 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=e1ef8015147f407c9d53385d1a4dd1f5
- Service: https://services5.arcgis.com/6czaFAhUmpKiwuMe/arcgis/rest/services/AIES_Transmission_Lines_View_Layer/FeatureServer
- Layer: `AIES_Transmission_Lines` (`esriGeometryPolyline`)
- Owner: `cthomas.aeso`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
