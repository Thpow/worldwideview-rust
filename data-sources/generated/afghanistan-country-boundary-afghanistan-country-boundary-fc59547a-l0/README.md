# Afghanistan Country Boundary

WorldWideView Rust data-source package for `arcgis.fc59547a6358.l0`.

ArcGIS FeatureServer layer 'Afghanistan_Country_Boundary' from 'Afghanistan Country Boundary'. This spatial dataset provides the delimitation and composition of the Afghanistan province boundaries and forms one of the Common Operational Datasets (COD) for the humanitarian community. It comprises 34 province boundaries, and is attributed with the AGCHO administrative codes and names (Dari and English).

- ArcGIS item: https://www.arcgis.com/home/item.html?id=fc59547a635842ddb29fea80c70ac2c9
- Service: https://services5.arcgis.com/njRHYVhl2CMXMsap/arcgis/rest/services/Afghanistan_Country_Boundary/FeatureServer
- Layer: `Afghanistan_Country_Boundary` (`esriGeometryPolygon`)
- Owner: `cheriyan.kevin_umdmpsgis`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
