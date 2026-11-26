# USA Aquifers: Aquifers

WorldWideView Rust data-source package for `arcgis.e049a24713bf.l0`.

ArcGIS FeatureServer layer 'Aquifers' from 'USA Aquifers'. Aquifers of the 48 contiguous United States, Hawaii, Puerto Rico, and the U.S. Virgin Islands from the U.S. Geologic Survey's Ground Water Atlas of the United States, 2003 vintage. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=e049a24713bf4377aa9e8f268f960af4
- Service: https://services.arcgis.com/P3ePLMYs2RVChkJx/arcgis/rest/services/USA_Aquifers_Feature_Layer_view/FeatureServer
- Layer: `Aquifers` (`esriGeometryPolygon`)
- Owner: `esri_landscape2`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
