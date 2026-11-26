# Antiquities Layers — Monument Points

WorldWideView Rust data-source package for `arcgis.938c704bd453.l1`.

ArcGIS FeatureServer layer 'Monument Points' from 'Antiquities Layers'. The antiquity layers as provided by the States Museum

- ArcGIS item: https://www.arcgis.com/home/item.html?id=938c704bd4534a33a836e9d903d65e6d
- Service: https://services.arcgis.com/ICNdZmCzUU02e5fT/arcgis/rest/services/Antiquities_Layers/FeatureServer
- Layer: `Monument Points` (`esriGeometryPoint`)
- Owner: `ian.taylor_Digimap`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
