# Access to Healthcare Centres in Malawi — Malawi Healthcare Centres

WorldWideView Rust data-source package for `arcgis.52b6e1c0a3d8.l1`.

ArcGIS FeatureServer layer 'MalawiHealthcareCentres' from 'Access to Healthcare Centres in Malawi_WFL1'. This map shows how long it would take to walk or drive to local healthcare centres and hospitals in Malawi. This uses data from Humanitarian Open Street Maps, Humanitarian Data Exchange, and Global Midwives Hub. Sources: Healthcare centres: https://www.globalmidwiveshub.org/datasets/17a32100ef2549bbb62ff4f7702ac5db Roads data: https://data.humdata.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=52b6e1c0a3d848e4b7cf532da37abca7
- Service: https://services5.arcgis.com/YZ5sYKxzmHH2mL8Q/arcgis/rest/services/Access_to_Healthcare_Centres_in_Malawi_WFL1/FeatureServer
- Layer: `MalawiHealthcareCentres` (`esriGeometryPoint`)
- Owner: `Jamesos`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
