# Ferry Routes

WorldWideView Rust data-source package for `arcgis.bc0f7dffb12d.l0`.

ArcGIS FeatureServer layer 'Ferry Routes' from 'Ferry Routes'. This dataset can be used for analysis of transportation connections, for statistics on ridership, and for visualization purposes.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=bc0f7dffb12d4ce9a47bf890d6c09804
- Service: https://services.arcgis.com/xOi1kZaI0eWDREZv/arcgis/rest/services/NTAD_Ferry_Routes/FeatureServer
- Layer: `Ferry Routes` (`esriGeometryPolyline`)
- Owner: `USDOT_BTS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
