# USGS AZWSC Precip Streamflow 2

WorldWideView Rust data-source package for `arcgis.33104d5f582c.l94`.

ArcGIS FeatureServer layer 'USGS_AZWSC_Precip_Streamflow_2' from 'USGS_AZWSC_Precip_Streamflow_2'. This layer represents streamflow and precipitation sensors that have been deployed specifically to help inform researchers and NPS managers on the conditions of the Bright Angel Creek watershed which was significantly impacted by the Dragon Bravo wildfire in July/August 2025.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=33104d5f582c4738b555a61d85749a61
- Service: https://services.arcgis.com/v01gqwM5QqNysAAi/arcgis/rest/services/USGS_AZWSC_Precip_Streamflow_2/FeatureServer
- Layer: `USGS_AZWSC_Precip_Streamflow_2` (`esriGeometryPoint`)
- Owner: `tgushue@usgs.gov_USGS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
