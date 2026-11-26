# Displacement Risk Typology

WorldWideView Rust data-source package for `arcgis.517cfeef9fc4.l0`.

ArcGIS FeatureServer layer 'DisplacementRiskTypologyAnalysis_2015_2020' from 'Displacement Risk Typology'. Displacement risk typology calculated for census tracts in the City of Vancouver. Designed for use with Equity and Displacement Indices and related applications. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=517cfeef9fc4496f93321e5352a7c2cf
- Service: https://services.arcgis.com/oNvpY90qsPDizwkN/arcgis/rest/services/Displacement_Risk_Typology/FeatureServer
- Layer: `DisplacementRiskTypologyAnalysis_2015_2020` (`esriGeometryPolygon`)
- Owner: `CityOfVancouverGISAdmin`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
