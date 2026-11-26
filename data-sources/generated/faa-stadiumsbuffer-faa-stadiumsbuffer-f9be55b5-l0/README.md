# FAA Stadiums Buffer

WorldWideView Rust data-source package for `arcgis.f9be55b506d1.l0`.

ArcGIS FeatureServer layer 'FAA_StadiumsBuffer' from 'FAA_StadiumsBuffer'. Feature layer covering United States, part of FAA Data.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=f9be55b506d14a188a3245c3661ab6b6
- Service: https://services5.arcgis.com/DzCDf9ACTMZgB0Wd/arcgis/rest/services/FAA_StadiumsBuffer/FeatureServer
- Layer: `FAA_StadiumsBuffer` (`esriGeometryPolygon`)
- Owner: `asl_pipeline_prod`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
