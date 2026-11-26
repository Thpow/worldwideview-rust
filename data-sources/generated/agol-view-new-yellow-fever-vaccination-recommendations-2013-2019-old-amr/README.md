# AMRO Adm2 Vaccination Recommendation 2019

WorldWideView Rust data-source package for `arcgis.804e5e6982e5.l2`.

ArcGIS FeatureServer layer 'AMRO_Adm2_VaccinationRecommendation_2019' from 'AGOL_VIEW_NEW_Yellow_Fever_Vaccination_Recommendations_2013-2019_Old'. Yellow fever recommendation vaccination areas in the Americas (2013 to date). Contains environmental risk factors by ADM2

- ArcGIS item: https://www.arcgis.com/home/item.html?id=804e5e6982e5401fa307d610b95cf1bc
- Service: https://services.arcgis.com/5T5nSi527N4F7luB/arcgis/rest/services/VIEW_NEW_Yellow_Fever_Vaccination_Recommendations_2013-2019_view/FeatureServer
- Layer: `AMRO_Adm2_VaccinationRecommendation_2019` (`esriGeometryPolygon`)
- Owner: `PAHO_PHE-HIM_GIS_Content`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
