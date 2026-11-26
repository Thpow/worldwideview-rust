# Earthquake Zones of Required Investigation Maps and Reports — Regulatory Maps

WorldWideView Rust data-source package for `arcgis.c61399145472.l0`.

ArcGIS FeatureServer layer 'Regulatory Maps' from 'Earthquake Zones of Required Investigation Maps and Reports'. Regulatory maps and reports for Alquist-Priolo fault zones and landslide and liquefaction hazard zones.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=c61399145472450e8ee1ca93216f15e1
- Service: https://services2.arcgis.com/zr3KAIbsRSUyARHG/arcgis/rest/services/IW_Regulatory/FeatureServer
- Layer: `Regulatory Maps` (`esriGeometryPolygon`)
- Owner: `gis_cadoc`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
