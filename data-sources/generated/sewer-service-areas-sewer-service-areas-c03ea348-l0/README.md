# Sewer Service Areas: Sewer Service Areas

WorldWideView Rust data-source package for `arcgis.c03ea3481bb7.l0`.

ArcGIS FeatureServer layer 'Sewer Service Areas' from 'Sewer Service Areas'. Depicts the best available information on where sewer service is being provided and the city or district providing this service. These boundaries often differ from the corporate boundaries, including sewer utility district boundaries, which can be found in the DISTRICTS folder.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=c03ea3481bb74540a26b132f265ad49a
- Service: https://services.arcgis.com/Ej0PsM5Aw677QF1W/arcgis/rest/services/SEWER_SERV_AREA_2871/FeatureServer
- Layer: `Sewer Service Areas` (`esriGeometryPolygon`)
- Owner: `KingCounty`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
