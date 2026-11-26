# Yemen Attack Locations only deaths

WorldWideView Rust data-source package for `arcgis.51b670054c1c.l0`.

ArcGIS FeatureServer layer 'Yemen Attack Locations only deaths' from 'Yemen Civil War 2015 to 2021 WFS'. This feature shows attack locations against civilian populations in Yemen between 2015 - 2021. Attacks locations include those that led to civilian deaths and those that did not. Further, each administrative region is categorized by its total number of civilian deaths during the 2015-2021 time period.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=51b670054c1c4fde9c4b8ab4e5a432fe
- Service: https://services1.arcgis.com/0MSEUqKaxRlEPj5g/arcgis/rest/services/Yemen_Civil_War_2015_to_2021_WFS/FeatureServer
- Layer: `Yemen Attack Locations only deaths` (`esriGeometryPoint`)
- Owner: `atyris1_GISandData`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
