# Preserved Farmland of New Jersey — NJFPP Preserved Farms

WorldWideView Rust data-source package for `arcgis.f20260b686d0.l0`.

ArcGIS FeatureServer layer 'NJFPP_Preserved_Farms' from 'Preserved Farmland of New Jersey '. This New Jersey Farmland Preservation Program (NJFPP) dataset was developed as a geospatial inventory of farms preserved by the State Agriculture Development Committee (SADC) and its partners. The dataset represents the current configuration the preserved farms reflecting approved and completed post preservation subdivisions and lot consolidations.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=f20260b686d0432988a715534af9eec7
- Service: https://services.arcgis.com/gzSkSfQGxyX6dicF/arcgis/rest/services/NJFPP_Preserved_Farms/FeatureServer
- Layer: `NJFPP_Preserved_Farms` (`esriGeometryPolygon`)
- Owner: `veronica.labrie_njdasadc`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
