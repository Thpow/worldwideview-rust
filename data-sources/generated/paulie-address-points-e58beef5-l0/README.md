# Paulie — Address Points

WorldWideView Rust data-source package for `arcgis.e58beef5fcb7.l0`.

ArcGIS FeatureServer layer 'Address Points' from 'PAULIE'.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=e58beef5fcb74267b269a5ab28eb77d0
- Service: https://services1.arcgis.com/9meaaHE3uiba0zr8/arcgis/rest/services/PAULIE/FeatureServer
- Layer: `Address Points` (`esriGeometryPoint`)
- Owner: `CityofSaintPaul`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
