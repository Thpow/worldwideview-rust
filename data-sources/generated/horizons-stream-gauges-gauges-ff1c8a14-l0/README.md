# Horizons Stream Gauges

WorldWideView Rust data-source package for `arcgis.ff1c8a144c7d.l0`.

ArcGIS FeatureServer layer 'Gauges' from 'Horizons Stream Gauges'. Stream gauge locations in the Horizons region (Manawatu-Wanganui) of New Zealand. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=ff1c8a144c7d46c0ad132bdcea00f554
- Service: https://services1.arcgis.com/VuN78wcRdq1Oj69W/arcgis/rest/services/Horizons_Stream_Gauges/FeatureServer
- Layer: `Gauges` (`esriGeometryPoint`)
- Owner: `HorizonsRC`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
