# ADM GWR Settlements Pt 00

WorldWideView Rust data-source package for `arcgis.b7101403d135.l1`.

ArcGIS FeatureServer layer 'ADM_GWR_Settlements_Pt_00' from 'ADM_GWR_Settlements_Pt_00'. The intended uses as identified by the stakeholders of the CSDS are: An authoritative gazetteer of populated places in South Sudan A dataset for searching for settlement names (including alternative spellings) A GIS dataset that can be used in mapping for location and orientation of humanitarian teams A GIS dataset with PCODES that can provide repo

- ArcGIS item: https://www.arcgis.com/home/item.html?id=b7101403d13544f8af5d0023e9067162
- Service: https://services2.arcgis.com/gmEC1e2ecZnyynki/arcgis/rest/services/ADM_GWR_Settlements_Pt_00/FeatureServer
- Layer: `ADM_GWR_Settlements_Pt_00` (`esriGeometryPoint`)
- Owner: `orlaithtyrrell_GWR`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
