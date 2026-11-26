# Maricopa County Technical Education Districts: TechnicalEducationDistricts

WorldWideView Rust data-source package for `arcgis.f94d774fff47.l0`.

ArcGIS FeatureServer layer 'TechnicalEducationDistricts' from 'Maricopa County Technical Education Districts'. This layer depicts the boundaries of the Technical Education Districts within Maricopa County, Arizona and as well as the internal council districts. There are two Technical Education Districts within Maricopa County; West-MEC (Western Maricopa Education Center) and EVIT (East Valley Institute of Technology).

- ArcGIS item: https://www.arcgis.com/home/item.html?id=f94d774fff474e9cab2e1c7ee8478c2a
- Service: https://services.arcgis.com/ykpntM6e3tHvzKRJ/arcgis/rest/services/Maricopa_County_Technical_Education_Districts/FeatureServer
- Layer: `TechnicalEducationDistricts` (`esriGeometryPolygon`)
- Owner: `MaricopaElectionsGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
