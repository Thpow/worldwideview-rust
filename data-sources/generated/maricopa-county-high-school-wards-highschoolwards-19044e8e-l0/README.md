# Maricopa County High School Wards: HighSchoolWards

WorldWideView Rust data-source package for `arcgis.19044e8e3ff0.l0`.

ArcGIS FeatureServer layer 'HighSchoolWards' from 'Maricopa County High School Wards'. This dataset contains the internal wards/council districts of the High School Districts within Maricopa County which have wards/council districts.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=19044e8e3ff043aba73b9fe63ad97e03
- Service: https://services.arcgis.com/ykpntM6e3tHvzKRJ/arcgis/rest/services/Maricopa_County_High_School_Wards/FeatureServer
- Layer: `HighSchoolWards` (`esriGeometryPolygon`)
- Owner: `MaricopaElectionsGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
