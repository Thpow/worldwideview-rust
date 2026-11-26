# WW HCFCD Stream Gauges

WorldWideView Rust data-source package for `arcgis.ef0db17dba72.l0`.

ArcGIS FeatureServer layer 'WW_HCFCD_Stream_Gauges' from 'WW_HCFCD_Stream_Gauges'. Harris County Flood Control District flood gauges for The Woodlands area.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=ef0db17dba724100b0d8e91cbd0b74ad
- Service: https://services1.arcgis.com/nJVZLK9R17CrT7BY/arcgis/rest/services/WW_HCFCD_Stream_Gauges/FeatureServer
- Layer: `WW_HCFCD_Stream_Gauges` (`esriGeometryPoint`)
- Owner: `woodlandswater`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
