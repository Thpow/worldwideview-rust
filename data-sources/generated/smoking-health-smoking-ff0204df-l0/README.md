# Health Smoking

WorldWideView Rust data-source package for `arcgis.ff0204df036f.l0`.

ArcGIS FeatureServer layer 'Health_Smoking' from 'Smoking'. This layer represents the % of the population that are smokers. The act of smoking might have a higher risk of infection from COVID-19 due to increased contact of hands to mouth and transmission of the virus from hands to mucus membranes in the mouth. Individuals who share smoking products also have an increased risk of person to person transmissio

- ArcGIS item: https://www.arcgis.com/home/item.html?id=ff0204df036f48289b8dcd694bcc0c37
- Service: https://services1.arcgis.com/k3vhq11XkBNeeOfM/arcgis/rest/services/Smoking/FeatureServer
- Layer: `Health_Smoking` (`esriGeometryPolygon`)
- Owner: `SustainabilityOffice_cor`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
