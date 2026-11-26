# CDFI Fund Data — CDFI Bank Enterprise Award (BEA)

WorldWideView Rust data-source package for `arcgis.87949b848f71.l0`.

ArcGIS FeatureServer layer 'CDFI Bank Enterprise Award (BEA)' from 'CDFI Fund Data'. CDFI Bank Enterprise Award (BEA), Investment Area (IA), and New Market Tax Credit (NMTC) data.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=87949b848f71424aa81bf558ee1037a8
- Service: https://services1.arcgis.com/T0NPfOCJr9tmBN93/arcgis/rest/services/CDFI_BEA_ms/FeatureServer
- Layer: `CDFI Bank Enterprise Award (BEA)` (`esriGeometryPolygon`)
- Owner: `Kendal.Grubb@fdacs.gov_FDACS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
