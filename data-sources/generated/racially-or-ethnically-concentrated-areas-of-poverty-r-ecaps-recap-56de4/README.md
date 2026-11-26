# Racially or Ethnically Concentrated Areas of Poverty (R/ECAPs) — RECAP

WorldWideView Rust data-source package for `arcgis.56de4edea826.l15`.

ArcGIS FeatureServer layer 'RECAP' from 'Racially or Ethnically Concentrated Areas of Poverty (R/ECAPs)'. To assist communities in identifying racially/ethnically-concentrated areas of poverty (R/ECAPs), HUD has developed a census tract-based definition of R/ECAPs. The definition involves a racial/ethnic concentration threshold and a poverty test. The racial/ethnic concentration threshold is straightforward: R/ECAPs must have a non-white population of 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=56de4edea8264fe5a344da9811ef5d6e
- Service: https://services.arcgis.com/VTyQ9soqVukalItT/arcgis/rest/services/Racially_or_Ethnically_Concentrated_Areas_of_Poverty/FeatureServer
- Layer: `RECAP` (`esriGeometryPolygon`)
- Owner: `HUD.Official.Content`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
