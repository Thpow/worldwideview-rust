# AID — Mapping

WorldWideView Rust data-source package for `arcgis.aa8e1d851b1d.l0`.

ArcGIS FeatureServer layer 'Mapping' from 'AID'. Compilation of Andean Ignimbrites from 14°S to 28°S. Mapping was done using published maps and satellite imagery. References for each ignimbrite are given.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=aa8e1d851b1d4217918d58b5ad9386f1
- Service: https://services.arcgis.com/ZsdWaRdt8de0J6c5/arcgis/rest/services/AID/FeatureServer
- Layer: `Mapping` (`esriGeometryPolygon`)
- Owner: `Arigaion`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
