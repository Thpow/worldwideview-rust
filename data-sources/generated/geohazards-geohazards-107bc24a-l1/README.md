# Geohazards

WorldWideView Rust data-source package for `arcgis.107bc24a8dc7.l1`.

ArcGIS FeatureServer layer 'Geohazards' from 'Geohazards'. Landslide and Erosion Hazard as mapped by county staff

- ArcGIS item: https://www.arcgis.com/home/item.html?id=107bc24a8dc74d5f8d536d56f1d94b83
- Service: https://services8.arcgis.com/noCZ2SM2C0rVag8y/arcgis/rest/services/Geohazards/FeatureServer
- Layer: `Geohazards` (`esriGeometryPolygon`)
- Owner: `cepperson_cc`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
