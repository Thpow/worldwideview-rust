# Airspace and Defense — USA Military Bases

WorldWideView Rust data-source package for `arcgis.3a32555ab84c.l0`.

ArcGIS FeatureServer layer 'USA Military Bases' from 'Airspace and Defense'. U.S. Military Installations—Data provided by the Military Surface Deployment and Distribution Command- Transportation Engineering Agency

- ArcGIS item: https://www.arcgis.com/home/item.html?id=3a32555ab84c4f27a2b16eb38729d877
- Service: https://services.arcgis.com/hRUr1F8lE8Jq2uJo/arcgis/rest/services/milbases/FeatureServer
- Layer: `USA Military Bases` (`esriGeometryPolygon`)
- Owner: `layermanager`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
