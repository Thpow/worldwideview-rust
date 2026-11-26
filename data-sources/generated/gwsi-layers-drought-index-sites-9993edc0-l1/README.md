# GWSI Layers — Drought Index Sites

WorldWideView Rust data-source package for `arcgis.9993edc0d16d.l1`.

ArcGIS FeatureServer layer 'Drought_Index_Sites' from 'GWSI_Layers'. For use in the GWSI Web Application.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=9993edc0d16d4d46bdfc89f1f9b6bed4
- Service: https://services.arcgis.com/C34zQ7veRS0V1t04/arcgis/rest/services/GWSI_Layers/FeatureServer
- Layer: `Drought_Index_Sites` (`esriGeometryPoint`)
- Owner: `gis_svc`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
