# 2022 California Fire Perimeters WFIGS — Perimeters

WorldWideView Rust data-source package for `arcgis.5a40fd5c4f5f.l0`.

ArcGIS FeatureServer layer 'Perimeters' from '2022_California_Fire_Perimeters_WFIGS'. Best available 2022 perimeters for all known wildland fires for California from WFIGS fire history.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=5a40fd5c4f5f4b29b4909b2956bb0960
- Service: https://services3.arcgis.com/T4QMspbfLg3qTGWY/arcgis/rest/services/WFIGS_Interagency_Perimeters/FeatureServer
- Layer: `Perimeters` (`esriGeometryPolygon`)
- Owner: `egis.CALFIRE`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
