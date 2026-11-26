# ETO

WorldWideView Rust data-source package for `arcgis.bd64971ba8cb.l0`.

ArcGIS FeatureServer layer 'ETO' from 'ETO'. This dataset represents the BPA customers that are memebers of the Energy Trust of Oregon.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=bd64971ba8cb494f8a2a24bb33a3025b
- Service: https://services3.arcgis.com/Iz3chmSt4P7oOoZy/arcgis/rest/services/ETO/FeatureServer
- Layer: `ETO` (`esriGeometryPolygon`)
- Owner: `BPA_Publish`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
