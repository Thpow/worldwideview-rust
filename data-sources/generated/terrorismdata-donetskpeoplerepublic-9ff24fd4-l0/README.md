# Terrorism Data — Donetsk People Republic

WorldWideView Rust data-source package for `arcgis.9ff24fd467bf.l0`.

ArcGIS FeatureServer layer 'DonetskPeopleRepublic' from 'TerrorismData'. This data shows terrorism attacks by bombings or explosives from the Donetsk People Republic. START (National Consortium for the Study of Terrorism and Responses to Terrorism). (2021). Global Terrorism Database (GTD) [Dataset]. University of Maryland

- ArcGIS item: https://www.arcgis.com/home/item.html?id=9ff24fd467bf44df82b28d74e66ba1f9
- Service: https://services1.arcgis.com/Ezk9fcjSUkeadg6u/arcgis/rest/services/TerrorismData/FeatureServer
- Layer: `DonetskPeopleRepublic` (`esriGeometryPoint`)
- Owner: `cmahiya_uagis`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
