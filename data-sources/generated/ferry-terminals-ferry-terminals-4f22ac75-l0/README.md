# Ferry Terminals

WorldWideView Rust data-source package for `arcgis.4f22ac75a7b7.l0`.

ArcGIS FeatureServer layer 'Ferry Terminals' from 'Ferry Terminals'. This dataset can be used for visualization purposes and analysis of transportation connections.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=4f22ac75a7b741499d2f98741e7ff548
- Service: https://services.arcgis.com/xOi1kZaI0eWDREZv/arcgis/rest/services/NTAD_Ferry_Terminals/FeatureServer
- Layer: `Ferry Terminals` (`esriGeometryPoint`)
- Owner: `USDOT_BTS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
