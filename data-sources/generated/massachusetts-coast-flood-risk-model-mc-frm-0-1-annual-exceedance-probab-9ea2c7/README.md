# Massachusetts Coast Flood Risk Model (MC-FRM) 0.1% Annual Exceedance Probability — MA 0.1

WorldWideView Rust data-source package for `arcgis.7f9ef549b067.l0`.

ArcGIS FeatureServer layer 'MA 0.1 Percent Storm Exceedance Probability 2030' from 'Massachusetts Coast Flood Risk Model (MC-FRM) 0.1% Annual Exceedance Probability '. Projected coastal flooding in Massachusetts driven by sea level rise and storm surge for 2030, 2050 and 2070. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=7f9ef549b0674a77a301344f97512e7b
- Service: https://services1.arcgis.com/7iJyYTjCtKsZS1LR/arcgis/rest/services/Coastal_flooding_probability_1000yr_storms/FeatureServer
- Layer: `MA 0.1 Percent Storm Exceedance Probability 2030` (`esriGeometryPolygon`)
- Owner: `MassEOEEA`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
