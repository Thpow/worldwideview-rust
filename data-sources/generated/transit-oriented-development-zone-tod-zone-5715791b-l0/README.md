# Transit Oriented Development Zone — TOD Zone

WorldWideView Rust data-source package for `arcgis.5715791b7a02.l0`.

ArcGIS FeatureServer layer 'TOD Zone' from 'Transit Oriented Development Zone'. This layer demonstrates the Transit Oriented Development (TOD) Zone, defined in section 301.02 of the city's land use code. Zone is developed from high frequency routes operated by GCRTA: https://clevelandgis.maps.arcgis.com/home/item.html?id=ade9d80a2b6140bfb8693c3c52a1714e

- ArcGIS item: https://www.arcgis.com/home/item.html?id=5715791b7a024cc9ac64aada69465311
- Service: https://services3.arcgis.com/dty2kHktVXHrqO8i/arcgis/rest/services/Transit_Oriented_Development_Zone/FeatureServer
- Layer: `TOD Zone` (`esriGeometryPolygon`)
- Owner: `MMoss_ClevelandGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
