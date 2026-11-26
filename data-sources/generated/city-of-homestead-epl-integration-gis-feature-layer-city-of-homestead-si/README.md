# City of Homestead EPL Integration GIS Feature Layer: City of Homestead Site Address Points

WorldWideView Rust data-source package for `arcgis.27bbaf7418fd.l1`.

ArcGIS FeatureServer layer 'City of Homestead Site Address Points' from 'City of Homestead EPL Integration GIS Feature Layer'. This feature service contains the GIS layers that will be integrated into the City's Enterprise Permitting & Licensing software.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=27bbaf7418fd4466b0dda505fd508aa2
- Service: https://services3.arcgis.com/ITcE9rJLj52vEvej/arcgis/rest/services/City_of_Homestead_EPL_Integration_GIS_Feature_Layer/FeatureServer
- Layer: `City of Homestead Site Address Points` (`esriGeometryPoint`)
- Owner: `kmeyers.coh`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
