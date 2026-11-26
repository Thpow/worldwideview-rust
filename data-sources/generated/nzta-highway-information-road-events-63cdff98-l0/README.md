# NZTA Highway Information — Road Events

WorldWideView Rust data-source package for `arcgis.63cdff98eee5.l0`.

ArcGIS FeatureServer layer 'Road Events' from 'NZTA Highway Information'. This is currently a prototype NZTA TREIS Feed hosted by Eagle. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=63cdff98eee5499bbf292561aea22c1a
- Service: https://services.arcgis.com/XTtANUDT8Va4DLwI/arcgis/rest/services/NZTA_Highway_Information/FeatureServer
- Layer: `Road Events` (`esriGeometryPoint`)
- Owner: `eaglegis`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
