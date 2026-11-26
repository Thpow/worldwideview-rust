# River Nile — Nile Project

WorldWideView Rust data-source package for `arcgis.1b0147960ec2.l2`.

ArcGIS FeatureServer layer 'Nile_Project' from 'River Nile'. A vector reference layer showing the course of the River Nile adjacent to the study area in Dongola. This layer is utilized as a fundamental geographic landmark and environmental baseline constraint to ensure proper buffering and strategic alignment of the proposed solar energy zones

- ArcGIS item: https://www.arcgis.com/home/item.html?id=1b0147960ec247a4820c25350814f3bc
- Service: https://services7.arcgis.com/yiuFazTjHE8F5gzQ/arcgis/rest/services/Nile/FeatureServer
- Layer: `Nile_Project` (`esriGeometryPolyline`)
- Owner: `emoo@2025`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
