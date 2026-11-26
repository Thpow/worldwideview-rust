# Canada's Climate — Annual Mean Temp

WorldWideView Rust data-source package for `arcgis.d6021308a60e.l0`.

ArcGIS FeatureServer layer 'Annual Mean Temp' from 'Canada's Climate'. This feature service includes data on common variables of climate for Canada. Data for all layers represent mean values from 1951 to 1980.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=d6021308a60e4112abfc17f34193604b
- Service: https://services.arcgis.com/As5CFN3ThbQpy8Ph/arcgis/rest/services/Climate_Canada1/FeatureServer
- Layer: `Annual Mean Temp` (`esriGeometryPolygon`)
- Owner: `EsriCanadaEducation`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
