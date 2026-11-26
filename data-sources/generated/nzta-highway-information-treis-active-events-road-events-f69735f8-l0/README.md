# NZTA Highway Information TREIS - active events — Road Events

WorldWideView Rust data-source package for `arcgis.f69735f8684b.l0`.

ArcGIS FeatureServer layer 'Road Events' from 'NZTA Highway Information TREIS - active events'. This is currently a prototype NZTA TREIS Feed hosted by Eagle and created on October 9th, 2017.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=f69735f8684b41f8bbbd0c02752a212a
- Service: https://services.arcgis.com/XTtANUDT8Va4DLwI/arcgis/rest/services/NZTA_Highway_Information_TREIS_Feature_Layer_View/FeatureServer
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
