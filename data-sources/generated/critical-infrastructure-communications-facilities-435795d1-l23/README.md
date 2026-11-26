# Critical Infrastructure — Communications Facilities

WorldWideView Rust data-source package for `arcgis.435795d1f780.l23`.

ArcGIS FeatureServer layer 'Communications Facilities' from 'Critical Infrastructure'. A group layer containing the layer themes from the Critical Infrastructure developed by Balmoral and FDEP. This group is part of the assets from the Statewide Critical Assets Dataset.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=435795d1f78047a38c58a5d7a77f1d6a
- Service: https://services1.arcgis.com/nRHtyn3uE1kyzoYc/arcgis/rest/services/Critical_Infrastructure_2/FeatureServer
- Layer: `Communications Facilities` (`esriGeometryPoint`)
- Owner: `James.Cichon@FloridaDEP.gov_FDEP`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
