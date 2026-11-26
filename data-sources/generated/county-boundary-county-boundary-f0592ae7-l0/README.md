# County_Boundary: County Boundary

WorldWideView Rust data-source package for `arcgis.f0592ae7f0b3.l0`.

ArcGIS FeatureServer layer 'County Boundary' from 'County_Boundary'. To show the extent of the Napa County boundary using the California Government Code 23128 descriptions.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=f0592ae7f0b3441187cdb6355c81212d
- Service: https://services1.arcgis.com/Ko5rxt00spOfjMqj/arcgis/rest/services/County_Boundary/FeatureServer
- Layer: `County Boundary` (`esriGeometryPolygon`)
- Owner: `Napa_County_GIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
