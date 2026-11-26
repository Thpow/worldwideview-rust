# ADS Rain Gauge Accumulations — a74730

WorldWideView Rust data-source package for `arcgis.824ce19d695d.l0`.

ArcGIS FeatureServer layer 'a74730' from 'ADS Rain Gauge Accumulations'. Feature layer of 13 ADS-operated rain gauge locations with automatic updating from python script running in this Notebook: https://chattgis.maps.arcgis.com/home/notebook/notebook.html?id=f8b0c40da0c841aa993b99c7e14cbb3b Notebook fetches previous 72 hours worth of readings and calculates the accumulated totals for the past 1, 6, 12, 24, 48, and 72 h

- ArcGIS item: https://www.arcgis.com/home/item.html?id=824ce19d695d45a58c0cc4f91de7c21a
- Service: https://services2.arcgis.com/OIAIimblRxPs0xxc/arcgis/rest/services/RainGaugeAccumulations2/FeatureServer
- Layer: `a74730` (`esriGeometryPoint`)
- Owner: `jodonnell_CHATTGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
