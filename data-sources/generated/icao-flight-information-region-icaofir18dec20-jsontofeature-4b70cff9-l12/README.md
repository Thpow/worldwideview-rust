# ICAO Flight Information Region — ICAOFIR18 DEC20 JSON To Feature

WorldWideView Rust data-source package for `arcgis.4b70cff99cf1.l12`.

ArcGIS FeatureServer layer 'ICAOFIR18DEC20_JSONToFeature' from 'ICAO Flight Information Region'. This FIR is from Dec 18, 2020 and highlights the FIRs of the world. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=4b70cff99cf14565b6671a314c8ea6e8
- Service: https://services5.arcgis.com/62o2qANhRqripAuB/arcgis/rest/services/ICAO_Flight_Information_Region/FeatureServer
- Layer: `ICAOFIR18DEC20_JSONToFeature` (`esriGeometryPolygon`)
- Owner: `mseybert_aviation`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
