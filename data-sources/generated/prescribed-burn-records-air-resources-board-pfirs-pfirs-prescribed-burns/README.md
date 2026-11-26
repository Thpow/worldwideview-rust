# Prescribed Burn Records - Air Resources Board PFIRS — PFIRS Prescribed Burns

WorldWideView Rust data-source package for `arcgis.746f440e2fc0.l0`.

ArcGIS FeatureServer layer 'PFIRS Prescribed Burns' from 'Prescribed Burn Records - Air Resources Board PFIRS'. Records of prescribed burns with burn name, date, type, acreage, and managing agency across parts of California and nearby western areas.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=746f440e2fc04349af9b7febe447f504
- Service: https://services.arcgis.com/BLN4oKB0N1YSgvY8/arcgis/rest/services/Geojason/FeatureServer
- Layer: `PFIRS Prescribed Burns` (`esriGeometryPoint`)
- Owner: `WFTIIC_DM`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
