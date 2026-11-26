# CWPM Air Quality Management District Data — Air District Boundaries

WorldWideView Rust data-source package for `arcgis.4bdf66a2bf02.l0`.

ArcGIS FeatureServer layer 'Air District Boundaries' from 'CWPM Air Quality Management District Data'. CWPM air district boundary used for CWPM projects.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=4bdf66a2bf024cb2bde05c63ff8582fa
- Service: https://services1.arcgis.com/jUJYIo9tSA7EHvfZ/arcgis/rest/services/BurnPermits_AirDistrictBoundaries/FeatureServer
- Layer: `Air District Boundaries` (`esriGeometryPolygon`)
- Owner: `pfis01.CALFIRE`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
